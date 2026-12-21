use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyBag", feature = "Unity+Properties+PropertyBag")]
    class PropertyBag: __il::Il2CppObject {
        methods {
            static fn AcceptWithSpecializedVisitor<TContainer>(properties: __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>>, visitor: __il::Gc<crate::Unity::Properties::IPropertyBagVisitor>, container: __il::ByRefMut<TContainer>);
            static fn GetPropertyBag_1<TContainer>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>> = "GetPropertyBag";
            static fn GetPropertyBag_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Unity::Properties::IPropertyBag> = "GetPropertyBag";
            static fn Register<TContainer>(propertyBag: __il::Gc<crate::Unity::Properties::PropertyBag_1<TContainer>>);
            static fn RegisterList_0<TElement>() = "RegisterList";
            static fn RegisterList_1<TContainer, TElement>() = "RegisterList";
            static fn TryGetPropertyBagForValue<TValue>(value: __il::ByRefMut<TValue>, propertyBag: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IPropertyBag>>) -> bool;
        }
    }
}
