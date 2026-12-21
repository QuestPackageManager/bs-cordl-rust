use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SignalSenderAttribute")]
cordl_type! {
    #[il2cpp("", "SignalSenderAttribute", feature = "SignalSenderAttribute")]
    class SignalSenderAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
