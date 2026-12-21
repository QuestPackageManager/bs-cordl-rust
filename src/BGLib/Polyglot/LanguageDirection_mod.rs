use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LanguageDirection")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LanguageDirection")]
    enum LanguageDirection: i32 {
        LeftToRight = 0i32,
        RightToLeft = 1i32,
    }
}
