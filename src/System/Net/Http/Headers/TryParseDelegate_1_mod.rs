use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+TryParseDelegate_1")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "TryParseDelegate`1", feature = "System+Net+Http+Headers+TryParseDelegate_1")]
    class TryParseDelegate_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(value: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<T>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
