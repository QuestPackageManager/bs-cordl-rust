use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ListChangedEventHandler_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ListChangedEventHandler`1", feature = "UnityEngine+Rendering+ListChangedEventHandler_1")]
    class ListChangedEventHandler_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<T>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<T>>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<T>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<T>>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
