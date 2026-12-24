use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+StringComparer")]
cordl_type! {
    #[il2cpp("System", "StringComparer", feature = "System+StringComparer")]
    class StringComparer: __il::Il2CppObject, contract = StringComparer_Methods {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<__il::Il2CppString>>,
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<__il::Il2CppString>>,
            crate::System::Collections::IComparer,
            crate::System::Collections::IEqualityComparer,
        }
        methods {
            inst fn Compare_Il2CppObject_Il2CppObject0(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> i32 = "Compare";
            abstract(10) fn Compare_Il2CppString_Il2CppString1(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> i32 = "Compare";
            static fn Create(culture: __il::Gc<crate::System::Globalization::CultureInfo>, ignoreCase: bool) -> __il::Gc<crate::System::StringComparer>;
            inst fn Equals_Il2CppObject_Il2CppObject0(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            abstract(11) fn Equals_Il2CppString_Il2CppString1(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            inst fn GetHashCode_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "GetHashCode";
            abstract(12) fn GetHashCode_Il2CppString1(obj: __il::Gc<__il::Il2CppString>) -> i32 = "GetHashCode";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_InvariantCultureIgnoreCase() -> __il::Gc<crate::System::StringComparer>;
            static fn get_Ordinal() -> __il::Gc<crate::System::StringComparer>;
            static fn get_OrdinalIgnoreCase() -> __il::Gc<crate::System::StringComparer>;
        }
    }
}
