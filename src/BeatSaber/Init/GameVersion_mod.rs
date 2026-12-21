use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Init+GameVersion")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "GameVersion", feature = "BeatSaber+Init+GameVersion")]
    class GameVersion: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::BeatSaber::Init::GameVersion>>,
            crate::System::IEquatable_1<__il::Gc<crate::BeatSaber::Init::GameVersion>>,
        }
        fields {
            pub content: crate::BeatSaber::Init::GameVersion_Content,
            pub metadata: crate::System::Nullable_1<crate::BeatSaber::Init::GameVersion_Metadata>,
        }
        consts {
            kNumericPattern: &'static str = "0|[1-9]\\d*";
            kPascalCasePattern: &'static str = "(?:[A-Z][a-zA-Z]*)?";
        }
        types {
            #[cfg(feature = "BeatSaber+Init+GameVersion+BuildInfo")]
            pub BuildInfo = crate::BeatSaber::Init::GameVersion_BuildInfo;
            #[cfg(feature = "BeatSaber+Init+GameVersion+Content")]
            pub Content = crate::BeatSaber::Init::GameVersion_Content;
            #[cfg(feature = "BeatSaber+Init+GameVersion+Metadata")]
            pub Metadata = crate::BeatSaber::Init::GameVersion_Metadata;
            #[cfg(feature = "BeatSaber+Init+GameVersion+PreReleaseLabel")]
            pub PreReleaseLabel = crate::BeatSaber::Init::GameVersion_PreReleaseLabel;
            #[cfg(feature = "BeatSaber+Init+GameVersion+PreReleasePrefix")]
            pub PreReleasePrefix = crate::BeatSaber::Init::GameVersion_PreReleasePrefix;
        }
        methods {
            inst fn CompareTo(other: __il::Gc<crate::BeatSaber::Init::GameVersion>) -> i32;
            inst fn Equals(other: __il::Gc<crate::BeatSaber::Init::GameVersion>) -> bool;
            ctor fn New(content: crate::BeatSaber::Init::GameVersion_Content, metadata: crate::System::Nullable_1<crate::BeatSaber::Init::GameVersion_Metadata>);
            static fn Parse(version: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::BeatSaber::Init::GameVersion>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UpdatePlatformId(newPlatformId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::BeatSaber::Init::GameVersion>;
            inst fn _ctor(content: crate::BeatSaber::Init::GameVersion_Content, metadata: crate::System::Nullable_1<crate::BeatSaber::Init::GameVersion_Metadata>) = ".ctor";
            inst fn get_IsReleasable() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Init+GameVersion+BuildInfo")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "GameVersion/BuildInfo", feature = "BeatSaber+Init+GameVersion+BuildInfo")]
    struct GameVersion_BuildInfo {
        implements {
            crate::System::IComparable_1<crate::BeatSaber::Init::GameVersion_BuildInfo>,
            crate::System::IEquatable_1<crate::BeatSaber::Init::GameVersion_BuildInfo>,
        }
        fields {
            pub buildId: u64,
            pub platform: crate::BeatSaber::Init::RuntimePlatformType,
            pub platformId: __il::Gc<__il::Il2CppString>,
            pub platformIdIntValue: i32,
        }
        consts {
            kBuildIdGroupName: &'static str = "buildid";
            kBuildMetadataGroupName: &'static str = "buildmetadata";
            kPlatformGroupName: &'static str = "platform";
            kPlatformIdGroupName: &'static str = "platformid";
        }
        methods {
            inst fn CompareTo(other: crate::BeatSaber::Init::GameVersion_BuildInfo) -> i32;
            inst fn Equals(other: crate::BeatSaber::Init::GameVersion_BuildInfo) -> bool;
            static fn ExtractNumberFromPlatformId(inputPlatformId: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn Parse(buildMetadataValue: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::Init::GameVersion_BuildInfo;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(platform: crate::BeatSaber::Init::RuntimePlatformType, platformId: __il::Gc<__il::Il2CppString>, buildId: u64) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Init+GameVersion+Content")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "GameVersion/Content", feature = "BeatSaber+Init+GameVersion+Content")]
    struct GameVersion_Content {
        implements {
            crate::System::IComparable_1<crate::BeatSaber::Init::GameVersion_Content>,
            crate::System::IEquatable_1<crate::BeatSaber::Init::GameVersion_Content>,
        }
        fields {
            pub major: u32,
            pub minor: u32,
            pub patch: u32,
        }
        consts {
            kMajorGroupName: &'static str = "major";
            kMinorGroupName: &'static str = "minor";
            kPatchGroupName: &'static str = "patch";
            kVersionCorePattern: &'static str = "^(?<major>0|[1-9]\\d*)\\.(?<minor>0|[1-9]\\d*)\\.(?<patch>0|[1-9]\\d*)$";
            kVersionCorePatternOnStartOfString: &'static str = "^(?<major>0|[1-9]\\d*)\\.(?<minor>0|[1-9]\\d*)\\.(?<patch>0|[1-9]\\d*)";
        }
        methods {
            inst fn CompareTo(other: crate::BeatSaber::Init::GameVersion_Content) -> i32;
            inst fn Equals(other: crate::BeatSaber::Init::GameVersion_Content) -> bool;
            static fn ParseOnStartOf(versionCode: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::Init::GameVersion_Content;
            static fn Parse_Il2CppString0(versionCode: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::Init::GameVersion_Content = "Parse";
            static fn Parse_Il2CppString1(versionCore: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::Init::GameVersion_Content = "Parse";
            static fn ReadFromApplicationVersion() -> crate::BeatSaber::Init::GameVersion_Content;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(major: u32, minor: u32, patch: u32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Init+GameVersion+Metadata")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "GameVersion/Metadata", feature = "BeatSaber+Init+GameVersion+Metadata")]
    struct GameVersion_Metadata {
        implements {
            crate::System::IComparable_1<crate::BeatSaber::Init::GameVersion_Metadata>,
            crate::System::IEquatable_1<crate::BeatSaber::Init::GameVersion_Metadata>,
        }
        fields {
            pub preReleaseLabel: crate::BeatSaber::Init::GameVersion_PreReleaseLabel,
            pub buildInfo: crate::System::Nullable_1<crate::BeatSaber::Init::GameVersion_BuildInfo>,
        }
        methods {
            inst fn BuildInfoText() -> __il::Gc<__il::Il2CppString>;
            inst fn CompareTo(other: crate::BeatSaber::Init::GameVersion_Metadata) -> i32;
            inst fn Equals(other: crate::BeatSaber::Init::GameVersion_Metadata) -> bool;
            static fn ExtractSubStrings(versionMetadata: __il::Gc<__il::Il2CppString>, preReleaseLabelString: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, buildInfoString: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn Parse(versionMetadata: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::Init::GameVersion_Metadata;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_GameVersion_PreReleaseLabel_Nullable_1_1(preReleaseLabel: crate::BeatSaber::Init::GameVersion_PreReleaseLabel, buildInfo: crate::System::Nullable_1<crate::BeatSaber::Init::GameVersion_BuildInfo>) = ".ctor";
            inst fn _ctor_Nullable_1_0(buildInfo: crate::System::Nullable_1<crate::BeatSaber::Init::GameVersion_BuildInfo>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Init+GameVersion+PreReleaseLabel")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "GameVersion/PreReleaseLabel", feature = "BeatSaber+Init+GameVersion+PreReleaseLabel")]
    struct GameVersion_PreReleaseLabel {
        implements {
            crate::System::IComparable_1<crate::BeatSaber::Init::GameVersion_PreReleaseLabel>,
            crate::System::IEquatable_1<crate::BeatSaber::Init::GameVersion_PreReleaseLabel>,
        }
        fields {
            pub prefix: crate::BeatSaber::Init::GameVersion_PreReleasePrefix,
            pub label: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kPrereleaseLabelGroupName: &'static str = "prereleaselabel";
            kPrereleasePrefixGroupName: &'static str = "prereleaseprefix";
        }
        methods {
            inst fn CompareTo(other: crate::BeatSaber::Init::GameVersion_PreReleaseLabel) -> i32;
            inst fn Equals(other: crate::BeatSaber::Init::GameVersion_PreReleaseLabel) -> bool;
            static fn FirstLetterToUpper(value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetPrefixText() -> __il::Gc<__il::Il2CppString>;
            static fn Parse(releaseLabel: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::Init::GameVersion_PreReleaseLabel;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(prefix: crate::BeatSaber::Init::GameVersion_PreReleasePrefix, label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Init+GameVersion+PreReleasePrefix")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "GameVersion/PreReleasePrefix")]
    enum GameVersion_PreReleasePrefix: i32 {
        Alpha = 0i32,
        Beta = 10i32,
        Nightly = 20i32,
        ReleaseCandidate = 30i32,
    }
}
