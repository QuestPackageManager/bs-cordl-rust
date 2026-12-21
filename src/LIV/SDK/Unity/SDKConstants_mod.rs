use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKConstants")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKConstants", feature = "LIV+SDK+Unity+SDKConstants")]
    struct SDKConstants, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        consts {
            ENGINE_NAME: &'static str = "unity";
            SDK_ID: &'static str = "7R9Y1V7WEROGDMRF6F3ESO2C6F858GCD";
            SDK_VERSION: &'static str = "1.5.4";
        }
    }
}
