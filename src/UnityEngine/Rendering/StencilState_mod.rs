use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+StencilState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "StencilState", feature = "UnityEngine+Rendering+StencilState")]
    struct StencilState {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::StencilState>,
        }
        fields {
            pub m_Enabled: u8,
            pub m_ReadMask: u8,
            pub m_WriteMask: u8,
            pub m_Padding: u8,
            pub m_CompareFunctionFront: u8,
            pub m_PassOperationFront: u8,
            pub m_FailOperationFront: u8,
            pub m_ZFailOperationFront: u8,
            pub m_CompareFunctionBack: u8,
            pub m_PassOperationBack: u8,
            pub m_FailOperationBack: u8,
            pub m_ZFailOperationBack: u8,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StencilState0(other: crate::UnityEngine::Rendering::StencilState) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn SetCompareFunction(value: crate::UnityEngine::Rendering::CompareFunction);
            inst fn SetFailOperation(value: crate::UnityEngine::Rendering::StencilOp);
            inst fn SetPassOperation(value: crate::UnityEngine::Rendering::StencilOp);
            inst fn SetZFailOperation(value: crate::UnityEngine::Rendering::StencilOp);
            inst fn _ctor_CompareFunction_StencilOp_StencilOp_StencilOp1(enabled: bool, readMask: u8, writeMask: u8, compareFunctionFront: crate::UnityEngine::Rendering::CompareFunction, passOperationFront: crate::UnityEngine::Rendering::StencilOp, failOperationFront: crate::UnityEngine::Rendering::StencilOp, zFailOperationFront: crate::UnityEngine::Rendering::StencilOp, compareFunctionBack: crate::UnityEngine::Rendering::CompareFunction, passOperationBack: crate::UnityEngine::Rendering::StencilOp, failOperationBack: crate::UnityEngine::Rendering::StencilOp, zFailOperationBack: crate::UnityEngine::Rendering::StencilOp) = ".ctor";
            inst fn _ctor__cordl_bool_u8_u8_CompareFunction_StencilOp_StencilOp_StencilOp0(enabled: bool, readMask: u8, writeMask: u8, compareFunction: crate::UnityEngine::Rendering::CompareFunction, passOperation: crate::UnityEngine::Rendering::StencilOp, failOperation: crate::UnityEngine::Rendering::StencilOp, zFailOperation: crate::UnityEngine::Rendering::StencilOp) = ".ctor";
            inst fn get_compareFunctionBack() -> crate::UnityEngine::Rendering::CompareFunction;
            inst fn get_compareFunctionFront() -> crate::UnityEngine::Rendering::CompareFunction;
            static fn get_defaultValue() -> crate::UnityEngine::Rendering::StencilState;
            inst fn get_enabled() -> bool;
            inst fn get_failOperationBack() -> crate::UnityEngine::Rendering::StencilOp;
            inst fn get_failOperationFront() -> crate::UnityEngine::Rendering::StencilOp;
            inst fn get_passOperationBack() -> crate::UnityEngine::Rendering::StencilOp;
            inst fn get_passOperationFront() -> crate::UnityEngine::Rendering::StencilOp;
            inst fn get_readMask() -> u8;
            inst fn get_writeMask() -> u8;
            inst fn get_zFailOperationBack() -> crate::UnityEngine::Rendering::StencilOp;
            inst fn get_zFailOperationFront() -> crate::UnityEngine::Rendering::StencilOp;
            inst fn set_compareFunctionBack(value: crate::UnityEngine::Rendering::CompareFunction);
            inst fn set_compareFunctionFront(value: crate::UnityEngine::Rendering::CompareFunction);
            inst fn set_enabled(value: bool);
            inst fn set_failOperationBack(value: crate::UnityEngine::Rendering::StencilOp);
            inst fn set_failOperationFront(value: crate::UnityEngine::Rendering::StencilOp);
            inst fn set_passOperationBack(value: crate::UnityEngine::Rendering::StencilOp);
            inst fn set_passOperationFront(value: crate::UnityEngine::Rendering::StencilOp);
            inst fn set_readMask(value: u8);
            inst fn set_writeMask(value: u8);
            inst fn set_zFailOperationBack(value: crate::UnityEngine::Rendering::StencilOp);
            inst fn set_zFailOperationFront(value: crate::UnityEngine::Rendering::StencilOp);
        }
    }
}
