use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AppInitQuitRequestedException")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AppInitQuitRequestedException", feature = "BGLib+AppFlow+Initialization+AppInitQuitRequestedException")]
    class AppInitQuitRequestedException: crate::System::Exception, fields_at = 0x8c {
        fields {
            pub exitCode: i32,
        }
        methods {
            ctor fn New(exitCode: i32);
            inst fn _ctor(exitCode: i32) = ".ctor";
        }
    }
}
