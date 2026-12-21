use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RectOffset")]
cordl_type! {
    #[il2cpp("UnityEngine", "RectOffset", feature = "UnityEngine+RectOffset")]
    class RectOffset: __il::Il2CppObject {
        implements {
            crate::System::IFormattable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_SourceStyle: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "UnityEngine+RectOffset+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::RectOffset_BindingsMarshaller;
        }
        methods {
            inst fn Destroy();
            virtual(1) fn Finalize();
            static fn InternalCreate() -> crate::System::IntPtr;
            static fn InternalDestroy(ptr: crate::System::IntPtr);
            ctor fn New_0();
            ctor fn New_Il2CppObject_IntPtr1(sourceStyle: __il::Gc<__il::Il2CppObject>, source: crate::System::IntPtr);
            ctor fn New_i32_i32_i32_i32_2(left: i32, right: i32, top: i32, bottom: i32);
            inst fn Remove(rect: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect;
            static fn Remove_Injected(_unity_self: crate::System::IntPtr, rect: __il::ByRef<crate::UnityEngine::Rect>, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppObject_IntPtr1(sourceStyle: __il::Gc<__il::Il2CppObject>, source: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_2(left: i32, right: i32, top: i32, bottom: i32) = ".ctor";
            inst fn get_bottom() -> i32;
            static fn get_bottom_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_horizontal() -> i32;
            static fn get_horizontal_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_left() -> i32;
            static fn get_left_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_right() -> i32;
            static fn get_right_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_top() -> i32;
            static fn get_top_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_vertical() -> i32;
            static fn get_vertical_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn set_bottom(value: i32);
            static fn set_bottom_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_left(value: i32);
            static fn set_left_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_right(value: i32);
            static fn set_right_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_top(value: i32);
            static fn set_top_Injected(_unity_self: crate::System::IntPtr, value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+RectOffset+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "RectOffset/BindingsMarshaller", feature = "UnityEngine+RectOffset+BindingsMarshaller")]
    class RectOffset_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(rectOffset: __il::Gc<crate::UnityEngine::RectOffset>) -> crate::System::IntPtr;
        }
    }
}
