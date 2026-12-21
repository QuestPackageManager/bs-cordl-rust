use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ConversionRegistry")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ConversionRegistry", feature = "Unity+Properties+ConversionRegistry")]
    struct ConversionRegistry {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::Unity::Properties::ConversionRegistry>,
        }
        fields {
            pub m_Converters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Unity::Properties::ConversionRegistry_ConverterKey, __il::Gc<crate::System::Delegate>>>,
        }
        types {
            #[cfg(feature = "Unity+Properties+ConversionRegistry+ConverterKey")]
            pub ConverterKey = crate::Unity::Properties::ConversionRegistry_ConverterKey;
            #[cfg(feature = "Unity+Properties+ConversionRegistry+ConverterKeyComparer")]
            pub ConverterKeyComparer = crate::Unity::Properties::ConversionRegistry_ConverterKeyComparer;
        }
        methods {
            static fn Create() -> crate::Unity::Properties::ConversionRegistry;
            inst fn Equals(x: crate::Unity::Properties::ConversionRegistry, y: crate::Unity::Properties::ConversionRegistry) -> bool;
            inst fn GetConverter(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate>;
            inst fn GetHashCode(obj: crate::Unity::Properties::ConversionRegistry) -> i32;
            inst fn Register(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, converter: __il::Gc<crate::System::Delegate>);
            inst fn TryGetConverter(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, converter: __il::ByRefMut<__il::Gc<crate::System::Delegate>>) -> bool;
            inst fn _ctor(storage: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Unity::Properties::ConversionRegistry_ConverterKey, __il::Gc<crate::System::Delegate>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+ConversionRegistry+ConverterKey")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ConversionRegistry/ConverterKey", feature = "Unity+Properties+ConversionRegistry+ConverterKey")]
    struct ConversionRegistry_ConverterKey {
        fields {
            pub SourceType: __il::Gc<crate::System::Type>,
            pub DestinationType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn _ctor(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+ConversionRegistry+ConverterKeyComparer")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ConversionRegistry/ConverterKeyComparer", feature = "Unity+Properties+ConversionRegistry+ConverterKeyComparer")]
    class ConversionRegistry_ConverterKeyComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::Unity::Properties::ConversionRegistry_ConverterKey>,
        }
        methods {
            inst fn Equals(x: crate::Unity::Properties::ConversionRegistry_ConverterKey, y: crate::Unity::Properties::ConversionRegistry_ConverterKey) -> bool;
            inst fn GetHashCode(obj: crate::Unity::Properties::ConversionRegistry_ConverterKey) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
