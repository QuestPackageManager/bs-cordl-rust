use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentKeywords")]
cordl_type! {
    #[il2cpp("", "EnvironmentKeywords", feature = "EnvironmentKeywords")]
    class EnvironmentKeywords: __il::Il2CppObject {
        fields {
            pub _environmentKeywords: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>,
            pub _environmentKeywordsSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn HasKeyword(keyword: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(environmentKeywords: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(environmentKeywords: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_environmentKeywords() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
