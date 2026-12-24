use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyBag_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyBag`1", feature = "Unity+Properties+PropertyBag_1")]
    class PropertyBag_1<TContainer>: __il::Il2CppObject, contract = PropertyBag_1_Methods {
        implements {
            crate::Unity::Properties::IConstructor,
            crate::Unity::Properties::IConstructor_1<TContainer>,
            crate::Unity::Properties::IPropertyBag,
            crate::Unity::Properties::IPropertyBag_1<TContainer>,
            crate::Unity::Properties::Internal::IPropertyBagRegister,
        }
        fields {
            pub _InstantiationKind_k__BackingField: crate::Unity::Properties::InstantiationKind,
        }
        methods {
            inst fn Accept(visitor: __il::Gc<crate::Unity::Properties::ITypeVisitor>);
            abstract(12) fn GetProperties_0() -> crate::Unity::Properties::PropertyCollection_1<TContainer> = "GetProperties";
            abstract(13) fn GetProperties_ByRefMut1(container: __il::ByRefMut<TContainer>) -> crate::Unity::Properties::PropertyCollection_1<TContainer> = "GetProperties";
            virtual(15) fn Instantiate() -> TContainer;
            ctor fn New();
            inst fn Unity_Properties_IConstructor_TContainer__Instantiate() -> TContainer = "Unity.Properties.IConstructor<TContainer>.Instantiate";
            inst fn Unity_Properties_IConstructor_get_InstantiationKind() -> crate::Unity::Properties::InstantiationKind = "Unity.Properties.IConstructor.get_InstantiationKind";
            inst fn Unity_Properties_IPropertyBag_Accept(visitor: __il::Gc<crate::Unity::Properties::IPropertyBagVisitor>, container: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) = "Unity.Properties.IPropertyBag.Accept";
            inst fn Unity_Properties_IPropertyBag_TContainer__Accept(visitor: __il::Gc<crate::Unity::Properties::IPropertyBagVisitor>, container: __il::ByRefMut<TContainer>) = "Unity.Properties.IPropertyBag<TContainer>.Accept";
            inst fn Unity_Properties_IPropertyBag_TContainer__GetProperties_0() -> crate::Unity::Properties::PropertyCollection_1<TContainer> = "Unity.Properties.IPropertyBag<TContainer>.GetProperties";
            inst fn Unity_Properties_IPropertyBag_TContainer__GetProperties_ByRefMut1(container: __il::ByRefMut<TContainer>) -> crate::Unity::Properties::PropertyCollection_1<TContainer> = "Unity.Properties.IPropertyBag<TContainer>.GetProperties";
            inst fn Unity_Properties_Internal_IPropertyBagRegister_Register() = "Unity.Properties.Internal.IPropertyBagRegister.Register";
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_InstantiationKind() -> crate::Unity::Properties::InstantiationKind;
        }
    }
}
