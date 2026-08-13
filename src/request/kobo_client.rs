use crate::{
    action::kobo,
    error::{Error, Result},
    message::Message,
    middleware::{auth_init::AuthInit, auth_retry_middleware::AuthRetryMiddleware},
    parse::html::{SignInPage, parse_sign_in_page},
    request::{
        INITIALIZATION, STORE_API,
        authentication::AuthResponse,
        book_list::{BookMetadata, LibrarySyncEntry},
        content_info::{ADOBE_DRM, ContentInfo, ContentKey, KDRM},
        resources::{KoboConfigurationResponse, Resources},
        token::Token,
    },
    user::{
        AFFILIATE, APPLICATION_VERSION, DEFAULT_PLATFORM_ID, DEVICE_OS, DEVICE_OS_VERSION,
        DISPLAY_PROFILE, User,
    },
};
use aes::{
    Aes128,
    cipher::{
        BlockModeDecrypt, KeyInit,
        block_padding::{NoPadding, Pkcs7},
    },
};
use base64::{Engine, engine::general_purpose};
use bytes::Bytes;
use iced::{
    Task,
    futures::{channel::mpsc, future},
    task,
};
use quick_xml::{Reader, Writer, XmlVersion, events::Event};
use reqwest::Client;
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Cursor, Read, Write},
    mem,
    path::PathBuf,
    sync::{Arc, LazyLock, RwLock},
};
use tokio::{fs::File, io::AsyncWriteExt};
use tokio_stream::StreamExt;
use url::Url;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

const TOKEN_TYPE: &str = "Bearer";
const SYNC_TOKEN_HEADER: &str = "x-kobo-synctoken";
const SYNC_HEADER: &str = "x-kobo-sync";
static TEMP_DIR: LazyLock<PathBuf> = LazyLock::new(env::temp_dir);
const ACTIVE_QUERY: &[(&str, &str)] = &[
    ("pwspid", DEFAULT_PLATFORM_ID),
    ("wsa", AFFILIATE),
    ("pwsav", APPLICATION_VERSION),
    ("pwsdm", DEFAULT_PLATFORM_ID),
    ("pwspos", DEVICE_OS),
    ("pwspov", DEVICE_OS_VERSION),
];

#[derive(Debug, Clone)]
pub struct KoboClient {
    pub user: User,
    pub client: Client,
    pub resources: Resources,
    pub auth_token: Option<Arc<RwLock<Token>>>,
    pub poll_handle: Option<task::Handle>,
    pub on_refresh: mpsc::UnboundedSender<Message>,
}

impl KoboClient {
    pub fn authenticate(&self) -> Task<Result<AuthResponse>> {
        let (client, request) = self
            .client
            .post(&self.resources.device_auth)
            .json(&self.user.auth_post())
            .build_split();
        Task::future(async move {
            let response = client.execute(request?).await?.error_for_status()?;
            let content = response.json::<AuthResponse>().await?;
            if content.token_type != TOKEN_TYPE {
                return Err(Error::Error(String::from("Invalid token type")));
            }
            Ok(content)
        })
    }

    pub fn initialization(&self) -> Task<Result<Resources>> {
        let client = self.client_with_auth();
        Task::future(async move {
            let url = STORE_API.join(INITIALIZATION).unwrap();
            let response = client?.get(url).send().await?.error_for_status()?;
            let resources = response.json::<KoboConfigurationResponse>().await?;
            Ok(resources.resources)
        })
    }

    pub fn activate_on_web(&self) -> Task<Result<kobo::Action>> {
        let (client, request) = self
            .client
            .get(&self.resources.sign_in_page)
            .query(&("pwsdid", self.user.device_id.as_str()))
            .query(ACTIVE_QUERY)
            .build_split();
        Task::future(async move {
            let response = client.execute(request?).await?.error_for_status()?;
            let html = response.text().await?;
            let SignInPage { poll, qr, code } = parse_sign_in_page(&html)?;

            Ok(kobo::Action::Login { code, qr, poll })
        })
    }

    pub fn get_qr_code(&self, qr_path: String) -> Task<Result<Bytes>> {
        let client = self.client.clone();
        let auth_url = Url::parse(&self.resources.sign_in_page);
        Task::future(async move {
            let url = auth_url?.join(&qr_path)?;
            let response = client.get(url).send().await?.error_for_status()?;
            let image = response.bytes().await?;
            Ok(image)
        })
    }

    pub fn get_book_list(&self) -> Task<Result<Message>> {
        let client = self.client_with_auth();
        let url = Url::parse(&self.resources.library_sync);
        Task::future(async move {
            let client = client?;
            let url = url?;
            let mut books: Vec<BookMetadata> = Vec::new();
            let mut pending = Some(client.get(url.clone()).send().await?.error_for_status()?);

            while let Some(mut response) = pending.take() {
                let headers = mem::take(response.headers_mut());

                let next = headers
                    .get(SYNC_HEADER)
                    .is_some_and(|h| h.as_bytes() == b"continue")
                    .then(|| {
                        let mut builder = client.get(url.clone());
                        if let Some(sync_token) = headers.get(SYNC_TOKEN_HEADER) {
                            builder = builder.header(SYNC_TOKEN_HEADER, sync_token.clone());
                        }
                        builder.send()
                    });

                let content = match next {
                    Some(next) => {
                        let (content, next) =
                            future::join(response.json::<Vec<LibrarySyncEntry>>(), next).await;
                        pending = Some(next?.error_for_status()?);
                        content?
                    }
                    None => response.json::<Vec<LibrarySyncEntry>>().await?,
                };

                books.extend(
                    content
                        .into_iter()
                        .filter(|e| e.new_entitlement.book_entitlement.accessibility != "Preview")
                        .map(BookMetadata::from),
                );
            }

            let mut series: BTreeMap<String, Vec<BookMetadata>> = BTreeMap::new();
            for book in books {
                match series.get_mut(&book.series.name) {
                    Some(entry) => entry.push(book),
                    None => {
                        series.insert(book.series.name.clone(), vec![book]);
                    }
                }
            }
            series
                .values_mut()
                .for_each(|e| e.sort_unstable_by_key(|e| e.series.number_float));

            Ok(Message::SetBooks(series))
        })
    }

    pub fn get_book_cover(&self, id: String) -> Task<Result<Message>> {
        let url = self.resources.image_url(&id);
        let client = self.client.clone();
        Task::future(async move {
            let response = client.get(url).send().await?.error_for_status()?;
            let bytes = response.bytes().await?;
            Ok(Message::SetBookCover(id, bytes))
        })
    }

    pub fn download_raw_epub(
        &self,
        product_id: String,
        save_path: PathBuf,
    ) -> Task<Result<Message>> {
        let client = self.client_with_auth();
        let url = self.resources.content_access_book(&product_id);
        Task::future(async move {
            let client = client?;
            let mut content_info = client
                .get(url)
                .query(&[("DisplayProfile", DISPLAY_PROFILE)])
                .send()
                .await?
                .error_for_status()?
                .json::<ContentInfo>()
                .await?;

            let (drm_type, download_url) = content_info
                .content_url()
                .map(|c| (c.drm_type.clone(), c.download_url.clone()))
                .ok_or_else(|| Error::Error("No valid download urls found".to_string()))?;
            log::debug!("drm type: {drm_type}");

            let mut stream = client
                .get(download_url)
                .send()
                .await?
                .error_for_status()?
                .bytes_stream();

            let temp_path = TEMP_DIR.join(product_id);
            let mut file = File::create(&temp_path).await?;
            while let Some(bytes) = stream.next().await {
                file.write_all(&bytes?).await?;
            }
            file.flush().await?;

            let action = match drm_type.as_str() {
                ADOBE_DRM => kobo::Action::MoveFile {
                    temp_path,
                    save_path: save_path.with_extension("ade"),
                },
                KDRM => kobo::Action::RemoveKoboDrm {
                    temp_path,
                    save_path,
                    content_keys: mem::take(&mut content_info.content_keys),
                },
                _ => kobo::Action::MoveFile {
                    temp_path,
                    save_path,
                },
            };

            Ok(action.into())
        })
    }

    pub fn remove_kobo_drm(
        &self,
        temp_path: PathBuf,
        save_path: PathBuf,
        content_keys: Vec<ContentKey>,
    ) -> Task<Result<()>> {
        let key = self.user.sha256_key();

        Task::future(async move {
            let mut archive = ZipArchive::new(std::fs::File::open(&temp_path)?)?;
            let mut new_archive = ZipWriter::new(std::fs::File::create(save_path)?);
            for i in 0..archive.len() {
                let name = archive
                    .name_for_index(i)
                    .ok_or_else(|| Error::Error(format!("No name for zip entry {i}")))?
                    .to_string();

                match content_keys.iter().find(|e| e.name == name) {
                    Some(c) => {
                        let mut file = archive.by_index(i)?;
                        let mut content = Vec::new();
                        file.read_to_end(&mut content)?;
                        let content = decrypt_content(&key, content, &c.value)?;

                        new_archive.start_file(&name, SimpleFileOptions::default())?;
                        new_archive.write_all(&content)?;
                    }
                    None if name.ends_with("opf") => {
                        let mut file = archive.by_index(i)?;
                        let mut content = Vec::new();
                        file.read_to_end(&mut content)?;

                        if let Some(toc) = get_toc(&content)? {
                            content = with_toc(&content, toc)?;
                        }

                        new_archive.start_file(&name, SimpleFileOptions::default())?;
                        new_archive.write_all(&content)?;
                    }
                    None => new_archive.raw_copy_file(archive.by_index_raw(i)?)?,
                }
            }
            new_archive.finish()?.sync_all()?;
            drop(archive);
            fs::remove_file(temp_path)?;
            Ok(())
        })
    }

    pub fn client_with_auth(&self) -> Result<ClientWithMiddleware> {
        let auth_token = self
            .auth_token
            .as_ref()
            .ok_or(Error::Error("Auth token has not been set".to_string()))?;

        let client = ClientBuilder::new(self.client.clone())
            .with(AuthRetryMiddleware {
                token: auth_token.clone(),
                refresh_url: self.resources.device_refresh.clone(),
                client: self.client.clone(),
                on_refresh: self.on_refresh.clone(),
            })
            .with_init(AuthInit(auth_token.clone()))
            .build();
        Ok(client)
    }
}

type Aes128EcbDec = ecb::Decryptor<Aes128>;

pub fn decrypt_content(key: &[u8], mut content: Vec<u8>, content_key: &str) -> Result<Vec<u8>> {
    let mut content_key = general_purpose::STANDARD.decode(content_key)?;

    let decrypted_content_key =
        Aes128EcbDec::new_from_slice(key)?.decrypt_padded::<NoPadding>(&mut content_key)?;

    if content.is_empty() || content.len() % 16 != 0 {
        return Err(Error::Error(format!(
            "Encrypted content is not AES block aligned ({} bytes)",
            content.len()
        )));
    }

    let decrypted = Aes128EcbDec::new_from_slice(decrypted_content_key)?
        .decrypt_padded::<Pkcs7>(&mut content)?
        .to_vec();

    Ok(decrypted)
}

const NCX_MEDIA_TYPE: &[u8] = b"application/x-dtbncx+xml";

/// Find the `id` of the manifest item holding the NCX table of contents, which
/// is what `<spine toc="...">` references.
fn get_toc(content: &[u8]) -> Result<Option<String>> {
    let mut reader = Reader::from_str(str::from_utf8(content)?);

    loop {
        let tag = match reader.read_event()? {
            Event::Empty(tag) if tag.local_name().as_ref() == b"item" => tag,
            Event::Eof => return Ok(None),
            _ => continue,
        };

        let mut id = None;
        let mut is_ncx = false;
        for attribute in tag.attributes().flatten() {
            match attribute.key.local_name().as_ref() {
                b"id" => {
                    id = Some(
                        attribute
                            .normalized_value(XmlVersion::Implicit1_0)?
                            .into_owned(),
                    );
                }
                b"media-type" => is_ncx = attribute.value.as_ref() == NCX_MEDIA_TYPE,
                _ => (),
            }
        }

        if is_ncx && id.is_some() {
            return Ok(id);
        }
    }
}

pub fn with_toc(content: &[u8], toc: String) -> Result<Vec<u8>> {
    let mut reader = Reader::from_str(str::from_utf8(content)?);
    reader.config_mut().trim_text(true);
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);

    loop {
        match reader.read_event()? {
            Event::Start(tag) if tag.name().as_ref() == b"spine" => {
                let mut tag = tag.into_owned();
                tag.push_attribute(("toc", toc.as_str()));
                writer.write_event(Event::Start(tag))?;
            }
            Event::Eof => break,
            event => writer.write_event(event)?,
        }
    }

    Ok(writer.into_inner().into_inner())
}

impl KoboClient {
    pub fn set_auth_token(&mut self, response: AuthResponse) {
        self.auth_token = Some(Arc::new(RwLock::new(Token {
            access_token: response.access_token,
            refresh_token: response.refresh_token,
        })));

        if response.user_key.is_some() {
            self.user.user_key = response.user_key;
        }
    }

    pub fn set_resources(&mut self, resources: Resources) {
        self.resources = resources
    }

    pub fn set_poll_handle(&mut self, handle: task::Handle) {
        self.poll_handle = Some(handle.abort_on_drop());
    }

    pub fn drop_poll_handle(&mut self) {
        self.poll_handle = None;
    }
}

#[cfg(test)]
mod toc_tests {
    use super::*;

    const OPF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid">
  <metadata><dc:title xmlns:dc="http://purl.org/dc/elements/1.1/">T</dc:title></metadata>
  <manifest>
    <item id="cover" href="cover.xhtml" media-type="application/xhtml+xml"/>
    <item id="ncx-toc" href="OEBPS/toc.ncx" media-type="application/x-dtbncx+xml"/>
  </manifest>
  <spine>
    <itemref idref="cover"/>
  </spine>
</package>"#;

    #[test]
    fn finds_ncx_id() {
        assert_eq!(get_toc(OPF.as_bytes()).unwrap().as_deref(), Some("ncx-toc"));
    }

    #[test]
    fn none_when_absent() {
        let opf = OPF.replace("application/x-dtbncx+xml", "application/xhtml+xml");
        assert_eq!(get_toc(opf.as_bytes()).unwrap(), None);
    }

    #[test]
    fn handles_start_end_form_and_prefixes() {
        let opf = OPF.replace(
            r#"<item id="ncx-toc" href="OEBPS/toc.ncx" media-type="application/x-dtbncx+xml"/>"#,
            r#"<opf:item id="ncx-toc" media-type="application/x-dtbncx+xml" href="OEBPS/toc.ncx"></opf:item>"#,
        );
        assert_eq!(get_toc(opf.as_bytes()).unwrap().as_deref(), Some("ncx-toc"));
    }

    #[test]
    fn writes_idref_into_spine() {
        let out = with_toc(OPF.as_bytes(), "ncx-toc".to_string()).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains(r#"<spine toc="ncx-toc">"#), "{out}");
    }
}
