use zed_extension_api as zed;

struct OdocMldExtension;

impl zed::Extension for OdocMldExtension {
    fn new() -> Self {
        Self
    }
}

zed::register_extension!(OdocMldExtension);
