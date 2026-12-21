use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+OrdinalComparer")]
cordl_type! {
    #[il2cpp("System", "OrdinalComparer", feature = "System+OrdinalComparer")]
    class OrdinalComparer: crate::System::StringComparer {
        fields {
            pub _ignoreCase: bool,
        }
        methods {
            virtual(10) fn Compare(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(11) fn Equals_Il2CppString_Il2CppString0(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            virtual(2) fn GetHashCode_1() -> i32 = "GetHashCode";
            virtual(12) fn GetHashCode_Il2CppString0(obj: __il::Gc<__il::Il2CppString>) -> i32 = "GetHashCode";
            ctor fn New(ignoreCase: bool);
            inst fn _ctor(ignoreCase: bool) = ".ctor";
        }
    }
}
