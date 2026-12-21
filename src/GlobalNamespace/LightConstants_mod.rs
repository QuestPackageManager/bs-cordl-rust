use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightConstants")]
cordl_type! {
    #[il2cpp("", "LightConstants", feature = "LightConstants")]
    class LightConstants: __il::Il2CppObject {
        consts {
            kBaseLightId: i32 = 25i32;
            kLightProbeLightBakeIdPrefix: &'static str = "_LightProbeLightBakeId";
            kLightmapLightBakeIdPrefix: &'static str = "_LightmapLightBakeId";
        }
        types {
            #[cfg(feature = "LightConstants+BakeId")]
            pub BakeId = crate::GlobalNamespace::LightConstants_BakeId;
        }
        methods {
            static fn GetComputeFieldPropertyId(fieldName: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetLightProbeLightBakeIdPropertyId(bakeId: crate::GlobalNamespace::LightConstants_BakeId) -> i32;
            static fn GetLightmapLightBakeIdPropertyId(bakeId: crate::GlobalNamespace::LightConstants_BakeId) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_LightConstants+BakeId")]
cordl_type! {
    #[il2cpp("", "LightConstants/BakeId")]
    enum LightConstants_BakeId: i32 {
        A = 1i32,
        B = 2i32,
        C = 3i32,
        D = 4i32,
        E = 5i32,
        F = 6i32,
    }
}
