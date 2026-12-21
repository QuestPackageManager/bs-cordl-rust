use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXExpressionValues")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXExpressionValues", feature = "UnityEngine+VFX+VFXExpressionValues")]
    class VFXExpressionValues: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+VFXExpressionValues+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::VFX::VFXExpressionValues_BindingsMarshaller;
        }
        methods {
            static fn CreateExpressionValuesWrapper(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>;
            inst fn GetBool(nameID: i32) -> bool;
            static fn GetBool_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn GetFloat(nameID: i32) -> f32;
            static fn GetFloat_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> f32;
            inst fn GetInt(nameID: i32) -> i32;
            static fn GetInt_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> i32;
            inst fn GetUInt(nameID: i32) -> u32;
            static fn GetUInt_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> u32;
            inst fn GetVector3(nameID: i32) -> crate::UnityEngine::Vector3;
            static fn GetVector3_Injected(_unity_self: crate::System::IntPtr, nameID: i32, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXExpressionValues+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXExpressionValues/BindingsMarshaller", feature = "UnityEngine+VFX+VFXExpressionValues+BindingsMarshaller")]
    class VFXExpressionValues_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(vFXExpressionValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>) -> crate::System::IntPtr;
        }
    }
}
