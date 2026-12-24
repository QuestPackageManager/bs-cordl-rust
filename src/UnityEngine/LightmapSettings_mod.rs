use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightmapSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightmapSettings", feature = "UnityEngine+LightmapSettings")]
    class LightmapSettings: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            ctor fn New();
            static fn Reset();
            inst fn _ctor() = ".ctor";
            static fn get_bakedColorSpace() -> crate::UnityEngine::ColorSpace;
            static fn get_lightProbes() -> __il::Gc<crate::UnityEngine::LightProbes>;
            static fn get_lightProbes_Injected() -> crate::System::IntPtr;
            static fn get_lightmaps() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::LightmapData>>>;
            static fn get_lightmapsMode() -> crate::UnityEngine::LightmapsMode;
            static fn get_lightmapsModeLegacy() -> crate::UnityEngine::LightmapsModeLegacy;
            static fn set_bakedColorSpace(value: crate::UnityEngine::ColorSpace);
            static fn set_lightProbes(value: __il::Gc<crate::UnityEngine::LightProbes>);
            static fn set_lightProbes_Injected(value: crate::System::IntPtr);
            static fn set_lightmaps(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::LightmapData>>>);
            static fn set_lightmapsMode(value: crate::UnityEngine::LightmapsMode);
            static fn set_lightmapsModeLegacy(value: crate::UnityEngine::LightmapsModeLegacy);
        }
    }
}
