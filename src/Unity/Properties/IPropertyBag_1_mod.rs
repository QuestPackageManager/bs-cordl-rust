use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IPropertyBag_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IPropertyBag`1", feature = "Unity+Properties+IPropertyBag_1")]
    interface IPropertyBag_1<TContainer>, contract = IPropertyBag_1_Methods {
        implements {
            crate::Unity::Properties::IPropertyBag,
        }
        methods {
            virtual(2) fn Accept(visitor: __il::Gc<crate::Unity::Properties::IPropertyBagVisitor>, container: __il::ByRefMut<TContainer>);
            virtual(0) fn GetProperties_0() -> crate::Unity::Properties::PropertyCollection_1<TContainer> = "GetProperties";
            virtual(1) fn GetProperties_ByRefMut1(container: __il::ByRefMut<TContainer>) -> crate::Unity::Properties::PropertyCollection_1<TContainer> = "GetProperties";
        }
    }
}
