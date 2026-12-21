use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+MiscellaneousUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "MiscellaneousUtils", feature = "Newtonsoft+Json+Utilities+MiscellaneousUtils")]
    class MiscellaneousUtils: __il::Il2CppObject {
        methods {
            static fn ByteArrayCompare(a1: __il::Gc<__il::Il2CppArray<u8>>, a2: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            static fn CreateArgumentOutOfRangeException(paramName: __il::Gc<__il::Il2CppString>, actualValue: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ArgumentOutOfRangeException>;
            static fn GetLocalName(qualifiedName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetPrefix(qualifiedName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetQualifiedNameParts(qualifiedName: __il::Gc<__il::Il2CppString>, prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, localName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn GetRegexOptions(optionsText: __il::Gc<__il::Il2CppString>) -> crate::System::Text::RegularExpressions::RegexOptions;
            static fn ToString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn ValueEquals(objA: __il::Gc<__il::Il2CppObject>, objB: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn _cordl_Assert(condition: bool, message: __il::Gc<__il::Il2CppString>) = "Assert";
        }
    }
}
