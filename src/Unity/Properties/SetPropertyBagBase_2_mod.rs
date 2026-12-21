use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+SetPropertyBagBase_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "SetPropertyBagBase`2", feature = "Unity+Properties+SetPropertyBagBase_2")]
    class SetPropertyBagBase_2<TSet, TElement>: crate::Unity::Properties::PropertyBag_1<TSet> {
        implements {
            crate::Unity::Properties::ICollectionPropertyBagAccept_1<TSet>,
            crate::Unity::Properties::ICollectionPropertyBag_2<TSet, TElement>,
            crate::Unity::Properties::IKeyedProperties_2<TSet, __il::Gc<__il::Il2CppObject>>,
            crate::Unity::Properties::IPropertyBag,
            crate::Unity::Properties::IPropertyBag_1<TSet>,
            crate::Unity::Properties::ISetPropertyBagAccept_1<TSet>,
            crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>,
        }
        fields {
            pub m_Property: __il::Gc<crate::Unity::Properties::SetPropertyBagBase_2_SetElementProperty<TSet, TElement>>,
        }
        types {
            #[cfg(feature = "Unity+Properties+SetPropertyBagBase_2+SetElementProperty")]
            pub SetElementProperty = crate::Unity::Properties::SetPropertyBagBase_2_SetElementProperty<TSet, TElement>;
        }
        methods {
            inst fn GetPropertiesEnumerable(container: TSet) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Unity::Properties::IProperty_1<TSet>>>>;
            virtual(12) fn GetProperties_0() -> crate::Unity::Properties::PropertyCollection_1<TSet> = "GetProperties";
            virtual(13) fn GetProperties_ByRefMut1(container: __il::ByRefMut<TSet>) -> crate::Unity::Properties::PropertyCollection_1<TSet> = "GetProperties";
            ctor fn New();
            inst fn TryGetProperty(container: __il::ByRefMut<TSet>, key: __il::Gc<__il::Il2CppObject>, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty_1<TSet>>>) -> bool;
            inst fn Unity_Properties_ICollectionPropertyBagAccept_TSet__Accept(visitor: __il::Gc<crate::Unity::Properties::ICollectionPropertyBagVisitor>, container: __il::ByRefMut<TSet>) = "Unity.Properties.ICollectionPropertyBagAccept<TSet>.Accept";
            inst fn Unity_Properties_ISetPropertyBagAccept_TSet__Accept(visitor: __il::Gc<crate::Unity::Properties::ISetPropertyBagVisitor>, container: __il::ByRefMut<TSet>) = "Unity.Properties.ISetPropertyBagAccept<TSet>.Accept";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+SetPropertyBagBase_2+SetElementProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties", "SetPropertyBagBase`2/SetElementProperty", feature = "Unity+Properties+SetPropertyBagBase_2+SetElementProperty")]
    class SetPropertyBagBase_2_SetElementProperty<TSet, TElement>: crate::Unity::Properties::Property_2<TSet, TElement> {
        implements {
            crate::Unity::Properties::ISetElementProperty,
        }
        fields {
            pub m_Value: TElement,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<TSet>) -> TElement;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<TSet>, value: TElement);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectKey() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
