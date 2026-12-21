use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutNative")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutNative", feature = "UnityEngine+UIElements+Layout+LayoutNative")]
    class LayoutNative: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutNative+LayoutLogData")]
            pub LayoutLogData = crate::UnityEngine::UIElements::Layout::LayoutNative_LayoutLogData;
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutNative+LayoutLogEventType")]
            pub LayoutLogEventType = crate::UnityEngine::UIElements::Layout::LayoutNative_LayoutLogEventType;
        }
        methods {
            static fn CalculateLayout(node: crate::System::IntPtr, parentWidth: f32, parentHeight: f32, parentDirection: i32, state: crate::System::IntPtr, exceptionGCHandle: crate::System::IntPtr);
            static fn LayoutLog_Internal(nodePtr: crate::System::IntPtr, _cordl_type: crate::UnityEngine::UIElements::Layout::LayoutNative_LayoutLogEventType, message: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutNative+LayoutLogData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutNative/LayoutLogData", feature = "UnityEngine+UIElements+Layout+LayoutNative+LayoutLogData")]
    class LayoutNative_LayoutLogData: __il::Il2CppObject {
        fields {
            pub node: crate::UnityEngine::UIElements::Layout::LayoutNode,
            pub eventType: crate::UnityEngine::UIElements::Layout::LayoutNative_LayoutLogEventType,
            pub message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutNative+LayoutLogEventType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutNative/LayoutLogEventType")]
    enum LayoutNative_LayoutLogEventType: i32 {
        BeginLayout = 5i32,
        CacheUsage = 4i32,
        EndLayout = 6i32,
        Error = 1i32,
        Layout = 3i32,
        Measure = 2i32,
        None = 0i32,
    }
}
