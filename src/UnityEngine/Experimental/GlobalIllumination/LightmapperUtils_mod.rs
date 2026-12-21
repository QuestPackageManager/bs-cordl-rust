use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+LightmapperUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "LightmapperUtils", feature = "UnityEngine+Experimental+GlobalIllumination+LightmapperUtils")]
    class LightmapperUtils: __il::Il2CppObject {
        methods {
            static fn ApplyColorTemperature(cct: crate::UnityEngine::Color, lightColor: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::LinearColor>);
            static fn ExtractColorTemperature(l: __il::Gc<crate::UnityEngine::Light>) -> crate::UnityEngine::Color;
            static fn ExtractIndirect(l: __il::Gc<crate::UnityEngine::Light>) -> crate::UnityEngine::Experimental::GlobalIllumination::LinearColor;
            static fn ExtractInnerCone(l: __il::Gc<crate::UnityEngine::Light>) -> f32;
            static fn Extract_Light_ByRefMut1(l: __il::Gc<crate::UnityEngine::Light>, dir: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::DirectionalLight>) = "Extract";
            static fn Extract_Light_ByRefMut2(l: __il::Gc<crate::UnityEngine::Light>, point: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::PointLight>) = "Extract";
            static fn Extract_Light_ByRefMut3(l: __il::Gc<crate::UnityEngine::Light>, spot: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::SpotLight>) = "Extract";
            static fn Extract_Light_ByRefMut4(l: __il::Gc<crate::UnityEngine::Light>, rect: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::RectangleLight>) = "Extract";
            static fn Extract_Light_ByRefMut5(l: __il::Gc<crate::UnityEngine::Light>, disc: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::DiscLight>) = "Extract";
            static fn Extract_Light_ByRefMut6(l: __il::Gc<crate::UnityEngine::Light>, cookie: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::Cookie>) = "Extract";
            static fn Extract_LightmapBakeType0(baketype: crate::UnityEngine::LightmapBakeType) -> crate::UnityEngine::Experimental::GlobalIllumination::LightMode = "Extract";
        }
    }
}
