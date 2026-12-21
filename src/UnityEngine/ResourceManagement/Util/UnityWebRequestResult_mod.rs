use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+UnityWebRequestResult")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "UnityWebRequestResult", feature = "UnityEngine+ResourceManagement+Util+UnityWebRequestResult")]
    class UnityWebRequestResult: __il::Il2CppObject {
        fields {
            pub _Error_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ResponseCode_k__BackingField: i64,
            pub _Result_k__BackingField: crate::UnityEngine::Networking::UnityWebRequest_Result,
            pub _Method_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Url_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>);
            inst fn ShouldRetryDownloadError() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) = ".ctor";
            inst fn get_Error() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Method() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ResponseCode() -> i64;
            inst fn get_Result() -> crate::UnityEngine::Networking::UnityWebRequest_Result;
            inst fn get_Url() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Error(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
