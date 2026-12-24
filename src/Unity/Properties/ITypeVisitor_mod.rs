use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ITypeVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ITypeVisitor", feature = "Unity+Properties+ITypeVisitor")]
    interface ITypeVisitor, contract = ITypeVisitor_Methods {
        methods {
            virtual(0) fn Visit<TContainer>();
        }
    }
}
