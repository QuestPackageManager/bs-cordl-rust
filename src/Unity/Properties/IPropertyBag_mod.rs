use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IPropertyBag", feature = "Unity+Properties+IPropertyBag")]
    interface IPropertyBag, contract = IPropertyBag_Methods {
        methods {
            virtual(1) fn Accept_IPropertyBagVisitor_ByRefMut1(visitor: __il::Gc<crate::Unity::Properties::IPropertyBagVisitor>, container: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) = "Accept";
            virtual(0) fn Accept_ITypeVisitor0(visitor: __il::Gc<crate::Unity::Properties::ITypeVisitor>) = "Accept";
        }
    }
}
