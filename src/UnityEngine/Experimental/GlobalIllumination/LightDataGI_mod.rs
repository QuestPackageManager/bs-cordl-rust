use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+LightDataGI")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "LightDataGI", feature = "UnityEngine+Experimental+GlobalIllumination+LightDataGI")]
    struct LightDataGI {
        fields {
            pub entityId: crate::UnityEngine::EntityId,
            pub cookieTextureEntityId: crate::UnityEngine::EntityId,
            pub cookieScale: f32,
            pub color: crate::UnityEngine::Experimental::GlobalIllumination::LinearColor,
            pub indirectColor: crate::UnityEngine::Experimental::GlobalIllumination::LinearColor,
            pub orientation: crate::UnityEngine::Quaternion,
            pub position: crate::UnityEngine::Vector3,
            pub range: f32,
            pub coneAngle: f32,
            pub innerConeAngle: f32,
            pub shape0: f32,
            pub shape1: f32,
            pub _cordl_type: crate::UnityEngine::Experimental::GlobalIllumination::LightType,
            pub mode: crate::UnityEngine::Experimental::GlobalIllumination::LightMode,
            pub shadow: u8,
            pub falloff: crate::UnityEngine::Experimental::GlobalIllumination::FalloffType,
        }
        methods {
            inst fn InitNoBake(lightEntityId: crate::UnityEngine::EntityId);
            inst fn Init_ByRefMut0(light: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::DirectionalLight>, cookie: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::Cookie>) = "Init";
            inst fn Init_ByRefMut1(light: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::PointLight>, cookie: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::Cookie>) = "Init";
            inst fn Init_ByRefMut2(light: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::SpotLight>, cookie: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::Cookie>) = "Init";
            inst fn Init_ByRefMut3(light: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::RectangleLight>, cookie: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::Cookie>) = "Init";
            inst fn Init_ByRefMut4(light: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::DiscLight>, cookie: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::Cookie>) = "Init";
            inst fn Init_ByRefMut5(light: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::DirectionalLight>) = "Init";
            inst fn Init_ByRefMut6(light: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::PointLight>) = "Init";
            inst fn Init_ByRefMut7(light: __il::ByRefMut<crate::UnityEngine::Experimental::GlobalIllumination::SpotLight>) = "Init";
        }
    }
}
