use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidAssetPackUseMobileDataRequestResult")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPackUseMobileDataRequestResult", feature = "UnityEngine+Android+AndroidAssetPackUseMobileDataRequestResult")]
    class AndroidAssetPackUseMobileDataRequestResult: __il::Il2CppObject {
        fields {
            pub _allowed_k__BackingField: bool,
        }
        methods {
            ctor fn New(allowed: bool);
            inst fn _ctor(allowed: bool) = ".ctor";
        }
    }
}
