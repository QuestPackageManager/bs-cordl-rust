use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IPropertyBagVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IPropertyBagVisitor", feature = "Unity+Properties+IPropertyBagVisitor")]
    interface IPropertyBagVisitor, contract = IPropertyBagVisitor_Methods {
        methods {
            virtual(0) fn Visit<TContainer>(properties: __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>>, container: __il::ByRefMut<TContainer>);
        }
    }
}
