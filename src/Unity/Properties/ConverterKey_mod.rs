use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ConverterKey")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ConverterKey", feature = "Unity+Properties+ConverterKey")]
    struct ConverterKey {
        implements {
            crate::System::IEquatable_1<crate::Unity::Properties::ConverterKey>,
        }
        fields {
            pub SourceType: __il::Gc<crate::System::Type>,
            pub DestinationType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn Equals_ConverterKey1(other: crate::Unity::Properties::ConverterKey) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn PrintMembers(builder: __il::Gc<crate::System::Text::StringBuilder>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
