use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+EnumerationOptions")]
cordl_type! {
    #[il2cpp("System.IO", "EnumerationOptions", feature = "System+IO+EnumerationOptions")]
    class EnumerationOptions: __il::Il2CppObject {
        fields {
            pub _RecurseSubdirectories_k__BackingField: bool,
            pub _IgnoreInaccessible_k__BackingField: bool,
            pub _AttributesToSkip_k__BackingField: crate::System::IO::FileAttributes,
            pub _MatchType_k__BackingField: crate::System::IO::MatchType,
            pub _MatchCasing_k__BackingField: crate::System::IO::MatchCasing,
            pub _ReturnSpecialDirectories_k__BackingField: bool,
        }
        methods {
            static fn FromSearchOption(searchOption: crate::System::IO::SearchOption) -> __il::Gc<crate::System::IO::EnumerationOptions>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AttributesToSkip() -> crate::System::IO::FileAttributes;
            static fn get_Compatible() -> __il::Gc<crate::System::IO::EnumerationOptions>;
            static fn get_CompatibleRecursive() -> __il::Gc<crate::System::IO::EnumerationOptions>;
            static fn get_Default() -> __il::Gc<crate::System::IO::EnumerationOptions>;
            inst fn get_IgnoreInaccessible() -> bool;
            inst fn get_MatchCasing() -> crate::System::IO::MatchCasing;
            inst fn get_MatchType() -> crate::System::IO::MatchType;
            inst fn get_RecurseSubdirectories() -> bool;
            inst fn get_ReturnSpecialDirectories() -> bool;
            inst fn set_AttributesToSkip(value: crate::System::IO::FileAttributes);
            inst fn set_IgnoreInaccessible(value: bool);
            inst fn set_MatchType(value: crate::System::IO::MatchType);
            inst fn set_RecurseSubdirectories(value: bool);
        }
    }
}
