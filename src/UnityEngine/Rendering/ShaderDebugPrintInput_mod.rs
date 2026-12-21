use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderDebugPrintInput")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderDebugPrintInput", feature = "UnityEngine+Rendering+ShaderDebugPrintInput")]
    struct ShaderDebugPrintInput {
        fields {
            pub _pos_k__BackingField: crate::UnityEngine::Vector2,
            pub _leftDown_k__BackingField: bool,
            pub _rightDown_k__BackingField: bool,
            pub _middleDown_k__BackingField: bool,
        }
        methods {
            inst fn String() -> __il::Gc<__il::Il2CppString>;
            inst fn get_leftDown() -> bool;
            inst fn get_middleDown() -> bool;
            inst fn get_pos() -> crate::UnityEngine::Vector2;
            inst fn get_rightDown() -> bool;
            inst fn set_leftDown(value: bool);
            inst fn set_middleDown(value: bool);
            inst fn set_pos(value: crate::UnityEngine::Vector2);
            inst fn set_rightDown(value: bool);
        }
    }
}
