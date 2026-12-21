use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ObjectGUIState")]
cordl_type! {
    #[il2cpp("UnityEngine", "ObjectGUIState", feature = "UnityEngine+ObjectGUIState")]
    class ObjectGUIState: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+ObjectGUIState+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::ObjectGUIState_BindingsMarshaller;
        }
        methods {
            inst fn Destroy();
            inst fn Dispose();
            virtual(1) fn Finalize();
            static fn Internal_Create() -> crate::System::IntPtr;
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ObjectGUIState+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "ObjectGUIState/BindingsMarshaller", feature = "UnityEngine+ObjectGUIState+BindingsMarshaller")]
    class ObjectGUIState_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(objectGUIState: __il::Gc<crate::UnityEngine::ObjectGUIState>) -> crate::System::IntPtr;
        }
    }
}
