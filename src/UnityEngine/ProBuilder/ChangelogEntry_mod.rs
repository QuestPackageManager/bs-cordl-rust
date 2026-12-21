use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ChangelogEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ChangelogEntry", feature = "UnityEngine+ProBuilder+ChangelogEntry")]
    class ChangelogEntry: __il::Il2CppObject {
        fields {
            pub m_VersionInfo: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>,
            pub m_ReleaseNotes: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(version: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>, releaseNotes: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(version: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>, releaseNotes: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_releaseNotes() -> __il::Gc<__il::Il2CppString>;
            inst fn get_versionInfo() -> __il::Gc<crate::UnityEngine::ProBuilder::SemVer>;
        }
    }
}
