use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXEventAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXEventAttribute", feature = "UnityEngine+VFX+VFXEventAttribute")]
    class VFXEventAttribute: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Owner: bool,
            pub m_VfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+VFXEventAttribute+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::VFX::VFXEventAttribute_BindingsMarshaller;
        }
        methods {
            static fn CreateEventAttributeWrapper() -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            inst fn Dispose();
            virtual(1) fn Finalize();
            inst fn HasBool(nameID: i32) -> bool;
            static fn HasBool_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasFloat(nameID: i32) -> bool;
            static fn HasFloat_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasInt(nameID: i32) -> bool;
            static fn HasInt_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasUint(nameID: i32) -> bool;
            static fn HasUint_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasVector2(nameID: i32) -> bool;
            static fn HasVector2_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasVector3(nameID: i32) -> bool;
            static fn HasVector3_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasVector4(nameID: i32) -> bool;
            static fn HasVector4_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            static fn Internal_Create() -> crate::System::IntPtr;
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            inst fn Internal_InitFromAsset(vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>);
            static fn Internal_InitFromAsset_Injected(_unity_self: crate::System::IntPtr, vfxAsset: crate::System::IntPtr);
            static fn Internal_InstanciateVFXEventAttribute(vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>) -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            ctor fn New_2();
            ctor fn New_IntPtr1(ptr: crate::System::IntPtr);
            ctor fn New_IntPtr__cordl_bool_VisualEffectAsset0(ptr: crate::System::IntPtr, owner: bool, vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>);
            inst fn Release();
            inst fn SetBool(nameID: i32, b: bool);
            static fn SetBool_Injected(_unity_self: crate::System::IntPtr, nameID: i32, b: bool);
            inst fn SetFloat(nameID: i32, f: f32);
            static fn SetFloat_Injected(_unity_self: crate::System::IntPtr, nameID: i32, f: f32);
            inst fn SetInt(nameID: i32, i: i32);
            static fn SetInt_Injected(_unity_self: crate::System::IntPtr, nameID: i32, i: i32);
            inst fn SetUint(nameID: i32, i: u32);
            static fn SetUint_Injected(_unity_self: crate::System::IntPtr, nameID: i32, i: u32);
            inst fn SetVector2(nameID: i32, v: crate::UnityEngine::Vector2);
            static fn SetVector2_Injected(_unity_self: crate::System::IntPtr, nameID: i32, v: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn SetVector3(nameID: i32, v: crate::UnityEngine::Vector3);
            static fn SetVector3_Injected(_unity_self: crate::System::IntPtr, nameID: i32, v: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn SetVector4(nameID: i32, v: crate::UnityEngine::Vector4);
            static fn SetVector4_Injected(_unity_self: crate::System::IntPtr, nameID: i32, v: __il::ByRef<crate::UnityEngine::Vector4>);
            inst fn SetWrapValue(ptrToEventAttribute: crate::System::IntPtr);
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_IntPtr1(ptr: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_IntPtr__cordl_bool_VisualEffectAsset0(ptr: crate::System::IntPtr, owner: bool, vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>) = ".ctor";
            inst fn get_vfxAsset() -> __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXEventAttribute+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXEventAttribute/BindingsMarshaller", feature = "UnityEngine+VFX+VFXEventAttribute+BindingsMarshaller")]
    class VFXEventAttribute_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToManaged(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            static fn ConvertToNative(eventAttibute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>) -> crate::System::IntPtr;
        }
    }
}
