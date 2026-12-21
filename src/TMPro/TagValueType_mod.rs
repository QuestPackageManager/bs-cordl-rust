use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TagValueType")]
cordl_type! {
    #[il2cpp("TMPro", "TagValueType")]
    enum TagValueType: i32 {
        ColorValue = 4i32,
        None = 0i32,
        NumericalValue = 1i32,
        StringValue = 2i32,
    }
}
