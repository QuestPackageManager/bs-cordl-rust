use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Changelog")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Changelog", feature = "UnityEngine+ProBuilder+Changelog")]
    class Changelog: __il::Il2CppObject {
        fields {
            pub m_Entries: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::ChangelogEntry>>>,
        }
        consts {
            k_ChangelogEntryPattern: &'static str = "(##\\s\\[[0-9]+\\.[0-9]+\\.[0-9]+(\\-[a-zA-Z]+(\\.[0-9]+)*)*\\])";
            k_VersionDatePattern: &'static str = "(?<=##\\s\\[.*\\]\\s-\\s)[0-9-]*";
            k_VersionInfoPattern: &'static str = "(?<=##\\s\\[).*(?=\\])";
        }
        methods {
            inst fn CreateEntry(version: __il::Gc<__il::Il2CppString>, contents: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::ProBuilder::ChangelogEntry>;
            ctor fn New(log: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(log: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_entries() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::ProBuilder::ChangelogEntry>>>;
        }
    }
}
