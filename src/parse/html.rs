use crate::error::Result;
use tl::ParserOptions;

const POLL_ENDPOINT: &str = "data-poll-endpoint";
const SECTION_ID: &str = "activateOnWeb";
const QR_CLASS: &str = "sign-in-qr";
const CODE: &str = "code";
const SRC: &str = "src";

pub fn parse_poll_path(html: &str) -> Result<String> {
    let dom = tl::parse(html, ParserOptions::default())?;
    let parser = dom.parser();
    let tag = dom
        .get_element_by_id(SECTION_ID)
        .and_then(|n| n.get(parser)?.as_tag())
        .ok_or("data-poll-endpoint not found")?;
    let poll_path = tag
        .attributes()
        .get(POLL_ENDPOINT)
        .flatten()
        .ok_or("data-poll-endpoint not found")?
        .as_utf8_str()
        .to_string();
    Ok(poll_path)
}

pub fn parse_qr_path(html: &str) -> Result<String> {
    let dom = tl::parse(html, ParserOptions::default())?;
    let parser = dom.parser();

    let tag = dom
        .get_elements_by_class_name(QR_CLASS)
        .last()
        .and_then(|n| n.get(parser)?.as_tag())
        .ok_or("qrcode not found")?;
    let qr_path = tag
        .attributes()
        .get(SRC)
        .flatten()
        .ok_or("qrcode not found")?
        .as_utf8_str()
        .to_string();

    Ok(qr_path)
}

pub fn parse_code(html: &str) -> Result<String> {
    let dom = tl::parse(html, ParserOptions::default())?;
    let parser = dom.parser();

    let tag = dom
        .get_elements_by_class_name(CODE)
        .last()
        .and_then(|n| n.get(parser)?.as_tag())
        .ok_or("qrcode not found")?;
    let code = tag.inner_text(parser);

    Ok(code.to_string())
}
