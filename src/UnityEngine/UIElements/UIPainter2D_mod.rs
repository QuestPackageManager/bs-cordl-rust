use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIPainter2D")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIPainter2D", feature = "UnityEngine+UIElements+UIPainter2D")]
    class UIPainter2D: __il::Il2CppObject {
        methods {
            static fn ClearSnapshots(handle: crate::System::IntPtr);
            static fn Create(computeBBox: bool) -> crate::System::IntPtr;
            static fn Destroy(handle: crate::System::IntPtr);
            static fn ExecuteSnapshotFromJob(painterHandle: crate::System::IntPtr, i: i32) -> crate::UnityEngine::UIElements::MeshWriteDataInterface;
            static fn ExecuteSnapshotFromJob_Injected(painterHandle: crate::System::IntPtr, i: i32, ret: __il::ByRefMut<crate::UnityEngine::UIElements::MeshWriteDataInterface>);
            static fn Reset(handle: crate::System::IntPtr);
        }
    }
}
