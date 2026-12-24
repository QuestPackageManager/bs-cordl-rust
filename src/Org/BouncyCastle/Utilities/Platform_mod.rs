use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Platform")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "Platform", feature = "Org+BouncyCastle+Utilities+Platform")]
    class Platform: __il::Il2CppObject, contract = Platform_Methods {
        methods {
            static fn CreateArrayList_0() -> __il::Gc<crate::System::Collections::IList> = "CreateArrayList";
            static fn CreateArrayList_ICollection2(collection: __il::Gc<crate::System::Collections::ICollection>) -> __il::Gc<crate::System::Collections::IList> = "CreateArrayList";
            static fn CreateArrayList_IEnumerable3(collection: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<crate::System::Collections::IList> = "CreateArrayList";
            static fn CreateArrayList_i32_1(capacity: i32) -> __il::Gc<crate::System::Collections::IList> = "CreateArrayList";
            static fn CreateHashtable_0() -> __il::Gc<crate::System::Collections::IDictionary> = "CreateHashtable";
            static fn CreateHashtable_IDictionary2(dictionary: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::System::Collections::IDictionary> = "CreateHashtable";
            static fn CreateHashtable_i32_1(capacity: i32) -> __il::Gc<crate::System::Collections::IDictionary> = "CreateHashtable";
            static fn CreateNotImplementedException(message: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn Dispose_Stream0(s: __il::Gc<crate::System::IO::Stream>) = "Dispose";
            static fn Dispose_TextWriter1(t: __il::Gc<crate::System::IO::TextWriter>) = "Dispose";
            static fn EndsWith(source: __il::Gc<__il::Il2CppString>, suffix: __il::Gc<__il::Il2CppString>) -> bool;
            static fn EqualsIgnoreCase(a: __il::Gc<__il::Il2CppString>, b: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GetEnvironmentVariable(variable: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetNewLine() -> __il::Gc<__il::Il2CppString>;
            static fn GetTypeName(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn IndexOf(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> i32;
            static fn LastIndexOf(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> i32;
            ctor fn New();
            static fn StartsWith(source: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ToLowerInvariant(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ToUpperInvariant(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
