use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HeaderParser")]
cordl_type! {
    #[il2cpp("System.Net", "HeaderParser", feature = "System+Net+HeaderParser")]
    class HeaderParser: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
