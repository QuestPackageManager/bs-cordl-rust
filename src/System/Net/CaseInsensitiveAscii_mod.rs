use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CaseInsensitiveAscii")]
cordl_type! {
    #[il2cpp("System.Net", "CaseInsensitiveAscii", feature = "System+Net+CaseInsensitiveAscii")]
    class CaseInsensitiveAscii: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
            crate::System::Collections::IEqualityComparer,
        }
        methods {
            inst fn Compare(firstObject: __il::Gc<__il::Il2CppObject>, secondObject: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Equals(firstObject: __il::Gc<__il::Il2CppObject>, secondObject: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn FastGetHashCode(myString: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetHashCode(myObject: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
