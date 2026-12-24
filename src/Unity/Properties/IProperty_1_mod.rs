use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IProperty_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IProperty`1", feature = "Unity+Properties+IProperty_1")]
    interface IProperty_1<TContainer>, contract = IProperty_1_Methods {
        implements {
            crate::Unity::Properties::IProperty,
            crate::Unity::Properties::IPropertyAccept_1<TContainer>,
        }
    }
}
