use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Assets+OVR+Scripts+FixMethodDelegate")]
cordl_type! {
    #[il2cpp("Assets.OVR.Scripts", "FixMethodDelegate", feature = "Assets+OVR+Scripts+FixMethodDelegate")]
    class FixMethodDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(obj: __il::Gc<crate::UnityEngine::Object>, isLastInSet: bool, selectedIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(obj: __il::Gc<crate::UnityEngine::Object>, isLastInSet: bool, selectedIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
