use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LocalizationImporter")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LocalizationImporter", feature = "BGLib+Polyglot+LocalizationImporter")]
    class LocalizationImporter: __il::Il2CppObject {
        methods {
            static fn ImportFromFiles(inputFiles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::Polyglot::LocalizationAsset>>>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>>;
            static fn ImportTextFile(text: __il::Gc<__il::Il2CppString>, result: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>>);
            static fn IsLineBreak(currentString: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
