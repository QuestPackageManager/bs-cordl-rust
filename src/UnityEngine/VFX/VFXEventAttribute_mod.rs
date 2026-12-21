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
            static fn Internal_Create() -> crate::System::IntPtr;
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            inst fn Internal_InitFromAsset(vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>);
            static fn Internal_InitFromAsset_Injected(_unity_self: crate::System::IntPtr, vfxAsset: crate::System::IntPtr);
            static fn Internal_InstanciateVFXEventAttribute(vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>) -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            ctor fn New(ptr: crate::System::IntPtr, owner: bool, vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>);
            inst fn Release();
            inst fn SetWrapValue(ptrToEventAttribute: crate::System::IntPtr);
            inst fn _ctor(ptr: crate::System::IntPtr, owner: bool, vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXEventAttribute+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXEventAttribute/BindingsMarshaller", feature = "UnityEngine+VFX+VFXEventAttribute+BindingsMarshaller")]
    class VFXEventAttribute_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(eventAttibute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>) -> crate::System::IntPtr;
        }
    }
}
