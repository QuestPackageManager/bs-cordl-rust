use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUIStyleState")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIStyleState", feature = "UnityEngine+GUIStyleState")]
    class GUIStyleState: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_SourceStyle: __il::Gc<crate::UnityEngine::GUIStyle>,
        }
        types {
            #[cfg(feature = "UnityEngine+GUIStyleState+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::GUIStyleState_BindingsMarshaller;
        }
        methods {
            inst fn Cleanup();
            static fn Cleanup_Injected(_unity_self: crate::System::IntPtr);
            virtual(1) fn Finalize();
            static fn GetGUIStyleState(sourceStyle: __il::Gc<crate::UnityEngine::GUIStyle>, source: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::GUIStyleState>;
            static fn Init() -> crate::System::IntPtr;
            ctor fn New_0();
            ctor fn New_GUIStyle_IntPtr1(sourceStyle: __il::Gc<crate::UnityEngine::GUIStyle>, source: crate::System::IntPtr);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_GUIStyle_IntPtr1(sourceStyle: __il::Gc<crate::UnityEngine::GUIStyle>, source: crate::System::IntPtr) = ".ctor";
            inst fn set_textColor(value: crate::UnityEngine::Color);
            static fn set_textColor_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Color>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GUIStyleState+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIStyleState/BindingsMarshaller", feature = "UnityEngine+GUIStyleState+BindingsMarshaller")]
    class GUIStyleState_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(guiStyleState: __il::Gc<crate::UnityEngine::GUIStyleState>) -> crate::System::IntPtr;
        }
    }
}
