use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+PropertyBagStore")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "PropertyBagStore", feature = "Unity+Properties+Internal+PropertyBagStore")]
    class PropertyBagStore: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Properties+Internal+PropertyBagStore+TypedStore_1")]
            pub TypedStore_1<TContainer> = crate::Unity::Properties::Internal::PropertyBagStore_TypedStore_1<TContainer>;
        }
        methods {
            static fn AddPropertyBag<TContainer>(propertyBag: __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>>);
            static fn CreatePropertyBagProvider();
            static fn GetPropertyBag_0<TContainer>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>> = "GetPropertyBag";
            static fn GetPropertyBag_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Unity::Properties::IPropertyBag> = "GetPropertyBag";
            static fn TryGetPropertyBagForValue<TValue>(value: __il::ByRefMut<TValue>, propertyBag: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IPropertyBag>>) -> bool;
            static fn get_ReflectedPropertyBagProvider() -> __il::Gc<crate::Unity::Properties::Internal::ReflectedPropertyBagProvider>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+PropertyBagStore+TypedStore_1")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "PropertyBagStore/TypedStore`1", feature = "Unity+Properties+Internal+PropertyBagStore+TypedStore_1")]
    struct PropertyBagStore_TypedStore_1<TContainer>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
