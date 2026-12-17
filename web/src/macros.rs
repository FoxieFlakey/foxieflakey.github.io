macro_rules! html {
    ($path:expr) => {
        (
            $path,
            Resource::PreprocessAndIncludeHtml(Cow::Borrowed(
                &include_bytes!(concat!("../../web_data/", $path))[..],
            )),
        )
    };
}

macro_rules! css {
    ($path:expr) => {
        (
            $path,
            Resource::Css(Cow::Borrowed(
                &include_bytes!(concat!("../../web_data/", $path))[..],
            )),
        )
    };
}

macro_rules! raw {
    ($path:expr) => {
        (
            $path,
            Resource::RawBytes(Cow::Borrowed(
                &include_bytes!(concat!("../../web_data/", $path))[..],
            )),
        )
    };
}

macro_rules! html_dep {
    ($path:expr) => {
        (
            $path,
            Resource::HtmlBuildResource(Cow::Borrowed(
                &include_bytes!(concat!("../../web_data/", $path))[..],
            )),
        )
    };
}

macro_rules! json {
    ($path:expr) => {
        (
            $path,
            Resource::Json(Cow::Borrowed(
                &include_bytes!(concat!("../../web_data/", $path))[..],
            )),
        )
    };
}

macro_rules! js {
    ($path:expr) => {
        (
            $path,
            Resource::JavaScript(Cow::Borrowed(
                &include_bytes!(concat!("../../web_data/", $path))[..],
            )),
        )
    };
}

macro_rules! wasm {
    ($path:expr) => {
        ($path, Resource::WasmRust)
    };
}

pub(crate) use css;
pub(crate) use html;
pub(crate) use html_dep;
pub(crate) use js;
pub(crate) use json;
pub(crate) use raw;
pub(crate) use wasm;
