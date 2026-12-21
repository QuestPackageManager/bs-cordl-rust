use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings", feature = "OVR+OpenVR+IVRSettings")]
    struct IVRSettings {
        fields {
            pub GetSettingsErrorNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRSettings__GetSettingsErrorNameFromEnum>,
            pub Sync: __il::Gc<crate::OVR::OpenVR::IVRSettings__Sync>,
            pub SetBool: __il::Gc<crate::OVR::OpenVR::IVRSettings__SetBool>,
            pub SetInt32: __il::Gc<crate::OVR::OpenVR::IVRSettings__SetInt32>,
            pub SetFloat: __il::Gc<crate::OVR::OpenVR::IVRSettings__SetFloat>,
            pub SetString: __il::Gc<crate::OVR::OpenVR::IVRSettings__SetString>,
            pub GetBool: __il::Gc<crate::OVR::OpenVR::IVRSettings__GetBool>,
            pub GetInt32: __il::Gc<crate::OVR::OpenVR::IVRSettings__GetInt32>,
            pub GetFloat: __il::Gc<crate::OVR::OpenVR::IVRSettings__GetFloat>,
            pub GetString: __il::Gc<crate::OVR::OpenVR::IVRSettings__GetString>,
            pub RemoveSection: __il::Gc<crate::OVR::OpenVR::IVRSettings__RemoveSection>,
            pub RemoveKeyInSection: __il::Gc<crate::OVR::OpenVR::IVRSettings__RemoveKeyInSection>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_GetBool")]
            pub _GetBool = crate::OVR::OpenVR::IVRSettings__GetBool;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_GetFloat")]
            pub _GetFloat = crate::OVR::OpenVR::IVRSettings__GetFloat;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_GetInt32")]
            pub _GetInt32 = crate::OVR::OpenVR::IVRSettings__GetInt32;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_GetSettingsErrorNameFromEnum")]
            pub _GetSettingsErrorNameFromEnum = crate::OVR::OpenVR::IVRSettings__GetSettingsErrorNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_GetString")]
            pub _GetString = crate::OVR::OpenVR::IVRSettings__GetString;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_RemoveKeyInSection")]
            pub _RemoveKeyInSection = crate::OVR::OpenVR::IVRSettings__RemoveKeyInSection;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_RemoveSection")]
            pub _RemoveSection = crate::OVR::OpenVR::IVRSettings__RemoveSection;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_SetBool")]
            pub _SetBool = crate::OVR::OpenVR::IVRSettings__SetBool;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_SetFloat")]
            pub _SetFloat = crate::OVR::OpenVR::IVRSettings__SetFloat;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_SetInt32")]
            pub _SetInt32 = crate::OVR::OpenVR::IVRSettings__SetInt32;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_SetString")]
            pub _SetString = crate::OVR::OpenVR::IVRSettings__SetString;
            #[cfg(feature = "OVR+OpenVR+IVRSettings+_Sync")]
            pub _Sync = crate::OVR::OpenVR::IVRSettings__Sync;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_GetBool")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_GetBool", feature = "OVR+OpenVR+IVRSettings+_GetBool")]
    class IVRSettings__GetBool: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_GetFloat")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_GetFloat", feature = "OVR+OpenVR+IVRSettings+_GetFloat")]
    class IVRSettings__GetFloat: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>) -> f32;
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>) -> f32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_GetInt32")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_GetInt32", feature = "OVR+OpenVR+IVRSettings+_GetInt32")]
    class IVRSettings__GetInt32: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_GetSettingsErrorNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_GetSettingsErrorNameFromEnum", feature = "OVR+OpenVR+IVRSettings+_GetSettingsErrorNameFromEnum")]
    class IVRSettings__GetSettingsErrorNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eError: crate::OVR::OpenVR::EVRSettingsError, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(eError: crate::OVR::OpenVR::EVRSettingsError) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_GetString")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_GetString", feature = "OVR+OpenVR+IVRSettings+_GetString")]
    class IVRSettings__GetString: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unValueLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unValueLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_RemoveKeyInSection")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_RemoveKeyInSection", feature = "OVR+OpenVR+IVRSettings+_RemoveKeyInSection")]
    class IVRSettings__RemoveKeyInSection: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_RemoveSection")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_RemoveSection", feature = "OVR+OpenVR+IVRSettings+_RemoveSection")]
    class IVRSettings__RemoveSection: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_SetBool")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_SetBool", feature = "OVR+OpenVR+IVRSettings+_SetBool")]
    class IVRSettings__SetBool: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, bValue: bool, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, bValue: bool, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_SetFloat")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_SetFloat", feature = "OVR+OpenVR+IVRSettings+_SetFloat")]
    class IVRSettings__SetFloat: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, flValue: f32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, flValue: f32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_SetInt32")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_SetInt32", feature = "OVR+OpenVR+IVRSettings+_SetInt32")]
    class IVRSettings__SetInt32: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, nValue: i32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, nValue: i32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_SetString")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_SetString", feature = "OVR+OpenVR+IVRSettings+_SetString")]
    class IVRSettings__SetString: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, pchValue: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, pchValue: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSettings+_Sync")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSettings/_Sync", feature = "OVR+OpenVR+IVRSettings+_Sync")]
    class IVRSettings__Sync: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(bForce: bool, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(bForce: bool, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
