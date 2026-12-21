use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ConversionRegistry")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ConversionRegistry", feature = "Unity+Properties+ConversionRegistry")]
    struct ConversionRegistry {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::Unity::Properties::ConversionRegistry>,
        }
        fields {
            pub m_Converters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Unity::Properties::ConverterKey, __il::Gc<crate::System::Delegate>>>,
            pub m_LazyConverters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Unity::Properties::ConverterKey, __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Delegate>>>>>,
        }
        methods {
            inst fn Apply(registry: crate::Unity::Properties::ConversionRegistry);
            static fn Create() -> crate::Unity::Properties::ConversionRegistry;
            inst fn Equals(x: crate::Unity::Properties::ConversionRegistry, y: crate::Unity::Properties::ConversionRegistry) -> bool;
            inst fn GetConverter(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate>;
            inst fn GetHashCode(obj: crate::Unity::Properties::ConversionRegistry) -> i32;
            inst fn LazyRegister(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, converter: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Delegate>>>);
            inst fn Register(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, converter: __il::Gc<crate::System::Delegate>);
            inst fn TryGetConverter(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, converter: __il::ByRefMut<__il::Gc<crate::System::Delegate>>) -> bool;
            inst fn _ctor(storage: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Unity::Properties::ConverterKey, __il::Gc<crate::System::Delegate>>>) = ".ctor";
        }
    }
}
