use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXExpressionValues")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXExpressionValues", feature = "UnityEngine+VFX+VFXExpressionValues")]
    class VFXExpressionValues: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        methods {
            static fn CreateExpressionValuesWrapper(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
