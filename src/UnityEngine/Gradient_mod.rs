use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Gradient")]
cordl_type! {
    #[il2cpp("UnityEngine", "Gradient", feature = "UnityEngine+Gradient")]
    class Gradient: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::Gradient>>,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_RequiresNativeCleanup: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Gradient+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Gradient_BindingsMarshaller;
        }
        methods {
            inst fn Cleanup();
            static fn Cleanup_Injected(_unity_self: crate::System::IntPtr);
            inst fn Equals_Gradient1(other: __il::Gc<crate::UnityEngine::Gradient>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Evaluate(_cordl_time: f32) -> crate::UnityEngine::Color;
            static fn Evaluate_Injected(_unity_self: crate::System::IntPtr, _cordl_time: f32, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            virtual(1) fn Finalize();
            virtual(2) fn GetHashCode() -> i32;
            static fn Init() -> crate::System::IntPtr;
            inst fn Internal_Equals(other: crate::System::IntPtr) -> bool;
            static fn Internal_Equals_Injected(_unity_self: crate::System::IntPtr, other: crate::System::IntPtr) -> bool;
            ctor fn New_0();
            ctor fn New_IntPtr1(ptr: crate::System::IntPtr);
            inst fn SetKeys_Il2CppArray_Il2CppArray0(colorKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientColorKey>>, alphaKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientAlphaKey>>) = "SetKeys";
            static fn SetKeys_Injected(_unity_self: crate::System::IntPtr, colorKeys: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, alphaKeys: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn SetKeys_ReadOnlySpan_1_ReadOnlySpan_1_1(colorKeys: crate::System::ReadOnlySpan_1<crate::UnityEngine::GradientColorKey>, alphaKeys: crate::System::ReadOnlySpan_1<crate::UnityEngine::GradientAlphaKey>) = "SetKeys";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IntPtr1(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_alphaKeys() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientAlphaKey>>;
            static fn get_alphaKeys_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_colorKeys() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientColorKey>>;
            static fn get_colorKeys_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_colorSpace() -> crate::UnityEngine::ColorSpace;
            static fn get_colorSpace_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::ColorSpace;
            inst fn get_mode() -> crate::UnityEngine::GradientMode;
            static fn get_mode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::GradientMode;
            inst fn set_alphaKeys(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientAlphaKey>>);
            static fn set_alphaKeys_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_colorKeys(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientColorKey>>);
            static fn set_colorKeys_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_colorSpace(value: crate::UnityEngine::ColorSpace);
            static fn set_colorSpace_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::ColorSpace);
            inst fn set_mode(value: crate::UnityEngine::GradientMode);
            static fn set_mode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::GradientMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Gradient+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "Gradient/BindingsMarshaller", feature = "UnityEngine+Gradient+BindingsMarshaller")]
    class Gradient_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(graident: __il::Gc<crate::UnityEngine::Gradient>) -> crate::System::IntPtr;
        }
    }
}
