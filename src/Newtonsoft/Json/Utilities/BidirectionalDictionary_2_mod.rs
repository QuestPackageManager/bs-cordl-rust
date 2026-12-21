use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+BidirectionalDictionary_2")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "BidirectionalDictionary`2", feature = "Newtonsoft+Json+Utilities+BidirectionalDictionary_2")]
    class BidirectionalDictionary_2<TFirst, TSecond>: __il::Il2CppObject {
        fields {
            pub _firstToSecond: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TFirst, TSecond>>,
            pub _secondToFirst: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TSecond, TFirst>>,
            pub _duplicateFirstErrorMessage: __il::Gc<__il::Il2CppString>,
            pub _duplicateSecondErrorMessage: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_IEqualityComparer_1_IEqualityComparer_1_1(firstEqualityComparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TFirst>>, secondEqualityComparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSecond>>);
            ctor fn New_IEqualityComparer_1_IEqualityComparer_1_Il2CppString_Il2CppString2(firstEqualityComparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TFirst>>, secondEqualityComparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSecond>>, duplicateFirstErrorMessage: __il::Gc<__il::Il2CppString>, duplicateSecondErrorMessage: __il::Gc<__il::Il2CppString>);
            inst fn Set(first: TFirst, second: TSecond);
            inst fn TryGetByFirst(first: TFirst, second: __il::ByRefMut<TSecond>) -> bool;
            inst fn TryGetBySecond(second: TSecond, first: __il::ByRefMut<TFirst>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEqualityComparer_1_IEqualityComparer_1_1(firstEqualityComparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TFirst>>, secondEqualityComparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSecond>>) = ".ctor";
            inst fn _ctor_IEqualityComparer_1_IEqualityComparer_1_Il2CppString_Il2CppString2(firstEqualityComparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TFirst>>, secondEqualityComparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSecond>>, duplicateFirstErrorMessage: __il::Gc<__il::Il2CppString>, duplicateSecondErrorMessage: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
