use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Display")]
cordl_type! {
    #[il2cpp("UnityEngine", "Display", feature = "UnityEngine+Display")]
    class Display: __il::Il2CppObject {
        fields {
            pub nativeDisplay: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+Display+DisplaysUpdatedDelegate")]
            pub DisplaysUpdatedDelegate = crate::UnityEngine::Display_DisplaysUpdatedDelegate;
        }
        methods {
            static fn FireDisplaysUpdated();
            static fn GetRenderingExtImpl(nativeDisplay: crate::System::IntPtr, w: __il::ByRefMut<i32>, h: __il::ByRefMut<i32>);
            static fn GetSystemExtImpl(nativeDisplay: crate::System::IntPtr, w: __il::ByRefMut<i32>, h: __il::ByRefMut<i32>);
            ctor fn New_0();
            ctor fn New_IntPtr1(nativeDisplay: crate::System::IntPtr);
            static fn RecreateDisplayList(nativeDisplay: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>);
            static fn RelativeMouseAt(inputMouseCoordinates: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn RelativeMouseAtImpl(x: i32, y: i32, rx: __il::ByRefMut<i32>, ry: __il::ByRefMut<i32>) -> i32;
            static fn RequiresSrgbBlitToBackbufferImpl(nativeDisplay: crate::System::IntPtr) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IntPtr1(nativeDisplay: crate::System::IntPtr) = ".ctor";
            static fn get_main() -> __il::Gc<crate::UnityEngine::Display>;
            inst fn get_renderingHeight() -> i32;
            inst fn get_renderingWidth() -> i32;
            inst fn get_requiresSrgbBlitToBackbuffer() -> bool;
            inst fn get_systemHeight() -> i32;
            inst fn get_systemWidth() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Display+DisplaysUpdatedDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine", "Display/DisplaysUpdatedDelegate", feature = "UnityEngine+Display+DisplaysUpdatedDelegate")]
    class Display_DisplaysUpdatedDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
