use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+InternalStringComparer")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "InternalStringComparer", feature = "System+Collections+Generic+InternalStringComparer")]
    class InternalStringComparer: crate::System::Collections::Generic::EqualityComparer_1<__il::Gc<__il::Il2CppString>> {
        methods {
            virtual(8) fn Equals(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(9) fn GetHashCode(obj: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(10) fn IndexOf(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
