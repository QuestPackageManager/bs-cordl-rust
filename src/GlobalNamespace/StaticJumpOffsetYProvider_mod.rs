use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StaticJumpOffsetYProvider")]
cordl_type! {
    #[il2cpp("", "StaticJumpOffsetYProvider", feature = "StaticJumpOffsetYProvider")]
    class StaticJumpOffsetYProvider: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IJumpOffsetYProvider,
        }
        fields {
            pub _initData: __il::Gc<crate::GlobalNamespace::StaticJumpOffsetYProvider_InitData>,
        }
        types {
            #[cfg(feature = "StaticJumpOffsetYProvider+InitData")]
            pub InitData = crate::GlobalNamespace::StaticJumpOffsetYProvider_InitData;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_jumpOffsetY() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_StaticJumpOffsetYProvider+InitData")]
cordl_type! {
    #[il2cpp("", "StaticJumpOffsetYProvider/InitData", feature = "StaticJumpOffsetYProvider+InitData")]
    class StaticJumpOffsetYProvider_InitData: __il::Il2CppObject {
        fields {
            pub jumpyYOffset: f32,
        }
        methods {
            ctor fn New(jumpyYOffset: f32);
            inst fn _ctor(jumpyYOffset: f32) = ".ctor";
        }
    }
}
