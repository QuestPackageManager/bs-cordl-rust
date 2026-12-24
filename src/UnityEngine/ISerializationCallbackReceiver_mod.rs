use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ISerializationCallbackReceiver")]
cordl_type! {
    #[il2cpp("UnityEngine", "ISerializationCallbackReceiver", feature = "UnityEngine+ISerializationCallbackReceiver")]
    interface ISerializationCallbackReceiver, contract = ISerializationCallbackReceiver_Methods {
        methods {
            virtual(1) fn OnAfterDeserialize();
            virtual(0) fn OnBeforeSerialize();
        }
    }
}
