use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataCallback_1")]
cordl_type! {
    #[il2cpp("", "BeatmapDataCallback`1", feature = "BeatmapDataCallback_1")]
    class BeatmapDataCallback_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(data: T, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(data: T);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
