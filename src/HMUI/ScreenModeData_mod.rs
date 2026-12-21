use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScreenModeData")]
cordl_type! {
    #[il2cpp("HMUI", "ScreenModeData", feature = "HMUI+ScreenModeData")]
    class ScreenModeData: __il::Il2CppObject {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub rotation: crate::UnityEngine::Vector3,
            pub scale: f32,
            pub radius: f32,
            pub offsetHeightByHeadPos: bool,
            pub yOffsetRelativeToHead: f32,
            pub minYPos: f32,
        }
        methods {
            ctor fn New(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Vector3, scale: f32, radius: f32, offsetHeightByHeadPos: bool, yOffsetRelativeToHead: f32, minYPos: f32);
            inst fn _ctor(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Vector3, scale: f32, radius: f32, offsetHeightByHeadPos: bool, yOffsetRelativeToHead: f32, minYPos: f32) = ".ctor";
        }
    }
}
