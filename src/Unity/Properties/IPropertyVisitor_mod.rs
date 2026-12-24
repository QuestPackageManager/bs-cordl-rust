use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IPropertyVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IPropertyVisitor", feature = "Unity+Properties+IPropertyVisitor")]
    interface IPropertyVisitor, contract = IPropertyVisitor_Methods {
        methods {
            virtual(0) fn Visit<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>);
        }
    }
}
