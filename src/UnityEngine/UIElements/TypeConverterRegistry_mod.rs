use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TypeConverterRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TypeConverterRegistry", feature = "UnityEngine+UIElements+TypeConverterRegistry")]
    struct TypeConverterRegistry {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::UnityEngine::UIElements::TypeConverterRegistry>,
        }
        fields {
            pub m_Converters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::UIElements::TypeConverterRegistry_ConverterKey, __il::Gc<crate::System::Delegate>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TypeConverterRegistry+ConverterKey")]
            pub ConverterKey = crate::UnityEngine::UIElements::TypeConverterRegistry_ConverterKey;
            #[cfg(feature = "UnityEngine+UIElements+TypeConverterRegistry+ConverterKeyComparer")]
            pub ConverterKeyComparer = crate::UnityEngine::UIElements::TypeConverterRegistry_ConverterKeyComparer;
        }
        methods {
            inst fn Apply(registry: crate::UnityEngine::UIElements::TypeConverterRegistry);
            static fn Create() -> crate::UnityEngine::UIElements::TypeConverterRegistry;
            inst fn Equals(x: crate::UnityEngine::UIElements::TypeConverterRegistry, y: crate::UnityEngine::UIElements::TypeConverterRegistry) -> bool;
            inst fn GetConverter(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate>;
            inst fn GetHashCode(obj: crate::UnityEngine::UIElements::TypeConverterRegistry) -> i32;
            inst fn Register(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, converter: __il::Gc<crate::System::Delegate>);
            inst fn TryGetConverter(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, converter: __il::ByRefMut<__il::Gc<crate::System::Delegate>>) -> bool;
            inst fn _ctor(storage: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::UIElements::TypeConverterRegistry_ConverterKey, __il::Gc<crate::System::Delegate>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TypeConverterRegistry+ConverterKey")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TypeConverterRegistry/ConverterKey", feature = "UnityEngine+UIElements+TypeConverterRegistry+ConverterKey")]
    struct TypeConverterRegistry_ConverterKey {
        fields {
            pub SourceType: __il::Gc<crate::System::Type>,
            pub DestinationType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn _ctor(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TypeConverterRegistry+ConverterKeyComparer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TypeConverterRegistry/ConverterKeyComparer", feature = "UnityEngine+UIElements+TypeConverterRegistry+ConverterKeyComparer")]
    class TypeConverterRegistry_ConverterKeyComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::UnityEngine::UIElements::TypeConverterRegistry_ConverterKey>,
        }
        methods {
            inst fn Equals(x: crate::UnityEngine::UIElements::TypeConverterRegistry_ConverterKey, y: crate::UnityEngine::UIElements::TypeConverterRegistry_ConverterKey) -> bool;
            inst fn GetHashCode(obj: crate::UnityEngine::UIElements::TypeConverterRegistry_ConverterKey) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
