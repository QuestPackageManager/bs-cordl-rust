use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls", feature = "Mono+Unity+UnityTls")]
    class UnityTls: __il::Il2CppObject {
        types {
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_ciphersuite")]
            pub unitytls_ciphersuite = crate::Mono::Unity::UnityTls_unitytls_ciphersuite;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_error_code")]
            pub unitytls_error_code = crate::Mono::Unity::UnityTls_unitytls_error_code;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_errorstate")]
            pub unitytls_errorstate = crate::Mono::Unity::UnityTls_unitytls_errorstate;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct")]
            pub unitytls_interface_struct = crate::Mono::Unity::UnityTls_unitytls_interface_struct;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_key")]
            pub unitytls_key = crate::Mono::Unity::UnityTls_unitytls_key;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_key_ref")]
            pub unitytls_key_ref = crate::Mono::Unity::UnityTls_unitytls_key_ref;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_log_level")]
            pub unitytls_log_level = crate::Mono::Unity::UnityTls_unitytls_log_level;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_protocol")]
            pub unitytls_protocol = crate::Mono::Unity::UnityTls_unitytls_protocol;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_tlsctx")]
            pub unitytls_tlsctx = crate::Mono::Unity::UnityTls_unitytls_tlsctx;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_tlsctx_callbacks")]
            pub unitytls_tlsctx_callbacks = crate::Mono::Unity::UnityTls_unitytls_tlsctx_callbacks;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_tlsctx_certificate_callback")]
            pub unitytls_tlsctx_certificate_callback = crate::Mono::Unity::UnityTls_unitytls_tlsctx_certificate_callback;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_tlsctx_protocolrange")]
            pub unitytls_tlsctx_protocolrange = crate::Mono::Unity::UnityTls_unitytls_tlsctx_protocolrange;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_tlsctx_read_callback")]
            pub unitytls_tlsctx_read_callback = crate::Mono::Unity::UnityTls_unitytls_tlsctx_read_callback;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_tlsctx_trace_callback")]
            pub unitytls_tlsctx_trace_callback = crate::Mono::Unity::UnityTls_unitytls_tlsctx_trace_callback;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_tlsctx_write_callback")]
            pub unitytls_tlsctx_write_callback = crate::Mono::Unity::UnityTls_unitytls_tlsctx_write_callback;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_tlsctx_x509verify_callback")]
            pub unitytls_tlsctx_x509verify_callback = crate::Mono::Unity::UnityTls_unitytls_tlsctx_x509verify_callback;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_x509_ref")]
            pub unitytls_x509_ref = crate::Mono::Unity::UnityTls_unitytls_x509_ref;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_x509list")]
            pub unitytls_x509list = crate::Mono::Unity::UnityTls_unitytls_x509list;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_x509list_ref")]
            pub unitytls_x509list_ref = crate::Mono::Unity::UnityTls_unitytls_x509list_ref;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_x509name")]
            pub unitytls_x509name = crate::Mono::Unity::UnityTls_unitytls_x509name;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_x509verify_callback")]
            pub unitytls_x509verify_callback = crate::Mono::Unity::UnityTls_unitytls_x509verify_callback;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_x509verify_result")]
            pub unitytls_x509verify_result = crate::Mono::Unity::UnityTls_unitytls_x509verify_result;
        }
        methods {
            static fn GetUnityTlsInterface() -> crate::System::IntPtr;
            static fn get_IsSupported() -> bool;
            static fn get_NativeInterface() -> __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct>;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_ciphersuite")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_ciphersuite")]
    enum UnityTls_unitytls_ciphersuite: u32 {
        UNITYTLS_CIPHERSUITE_INVALID = 16777215u32,
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_error_code")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_error_code")]
    enum UnityTls_unitytls_error_code: u32 {
        UNITYTLS_SUCCESS = 0u32,
        UNITYTLS_INVALID_ARGUMENT = 1u32,
        UNITYTLS_INVALID_FORMAT = 2u32,
        UNITYTLS_INVALID_PASSWORD = 3u32,
        UNITYTLS_INVALID_STATE = 4u32,
        UNITYTLS_BUFFER_OVERFLOW = 5u32,
        UNITYTLS_OUT_OF_MEMORY = 6u32,
        UNITYTLS_INTERNAL_ERROR = 7u32,
        UNITYTLS_NOT_SUPPORTED = 8u32,
        UNITYTLS_ENTROPY_SOURCE_FAILED = 9u32,
        UNITYTLS_STREAM_CLOSED = 10u32,
        UNITYTLS_DER_PARSE_ERROR = 11u32,
        UNITYTLS_KEY_PARSE_ERROR = 12u32,
        UNITYTLS_SSL_ERROR = 13u32,
        UNITYTLS_USER_CUSTOM_ERROR_START = 1048576u32,
        UNITYTLS_USER_WOULD_BLOCK = 1048577u32,
        UNITYTLS_USER_WOULD_BLOCK_READ = 1048578u32,
        UNITYTLS_USER_WOULD_BLOCK_WRITE = 1048579u32,
        UNITYTLS_USER_READ_FAILED = 1048580u32,
        UNITYTLS_USER_WRITE_FAILED = 1048581u32,
        UNITYTLS_USER_UNKNOWN_ERROR = 1048582u32,
        UNITYTLS_SSL_NEEDS_VERIFY = 1048583u32,
        UNITYTLS_HANDSHAKE_STEP = 1048584u32,
        UNITYTLS_USER_CUSTOM_ERROR_END = 2097152u32,
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_errorstate")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_errorstate", feature = "Mono+Unity+UnityTls+unitytls_errorstate")]
    struct UnityTls_unitytls_errorstate {
        fields {
            pub magic: u32,
            pub code: crate::Mono::Unity::UnityTls_unitytls_error_code,
            pub reserved: u64,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct", feature = "Mono+Unity+UnityTls+unitytls_interface_struct")]
    class UnityTls_unitytls_interface_struct: __il::Il2CppObject {
        fields {
            pub UNITYTLS_INVALID_HANDLE: u64,
            pub UNITYTLS_TLSCTX_PROTOCOLRANGE_DEFAULT: crate::Mono::Unity::UnityTls_unitytls_tlsctx_protocolrange,
            pub unitytls_errorstate_create: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_errorstate_create_t>,
            pub unitytls_errorstate_raise_error: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_errorstate_raise_error_t>,
            pub unitytls_key_get_ref: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_key_get_ref_t>,
            pub unitytls_key_parse_der: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_key_parse_der_t>,
            pub unitytls_key_parse_pem: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_key_parse_pem_t>,
            pub unitytls_key_free: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_key_free_t>,
            pub unitytls_x509_export_der: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509_export_der_t>,
            pub unitytls_x509list_get_ref: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_get_ref_t>,
            pub unitytls_x509list_get_x509: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_get_x509_t>,
            pub unitytls_x509list_create: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_create_t>,
            pub unitytls_x509list_append: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_append_t>,
            pub unitytls_x509list_append_der: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_append_der_t>,
            pub unitytls_x509list_append_pem: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_append_der_t>,
            pub unitytls_x509list_free: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_free_t>,
            pub unitytls_x509verify_default_ca: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509verify_default_ca_t>,
            pub unitytls_x509verify_explicit_ca: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509verify_explicit_ca_t>,
            pub unitytls_tlsctx_create_server: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_create_server_t>,
            pub unitytls_tlsctx_create_client: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_create_client_t>,
            pub unitytls_tlsctx_server_require_client_authentication: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_server_require_client_authentication_t>,
            pub unitytls_tlsctx_set_certificate_callback: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_certificate_callback_t>,
            pub unitytls_tlsctx_set_trace_callback: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_trace_callback_t>,
            pub unitytls_tlsctx_set_x509verify_callback: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_x509verify_callback_t>,
            pub unitytls_tlsctx_set_supported_ciphersuites: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_supported_ciphersuites_t>,
            pub unitytls_tlsctx_get_ciphersuite: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_get_ciphersuite_t>,
            pub unitytls_tlsctx_get_protocol: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_get_protocol_t>,
            pub unitytls_tlsctx_process_handshake: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_process_handshake_t>,
            pub unitytls_tlsctx_read: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_read_t>,
            pub unitytls_tlsctx_write: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_write_t>,
            pub unitytls_tlsctx_notify_close: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_notify_close_t>,
            pub unitytls_tlsctx_free: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_free_t>,
            pub unitytls_random_generate_bytes: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_random_generate_bytes_t>,
            pub unitytls_x509verify_result_to_string: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509verify_result_to_string_t>,
            pub unitytls_tlsctx_set_trace_level: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_trace_level_t>,
        }
        types {
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_errorstate_create_t")]
            pub unitytls_errorstate_create_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_errorstate_create_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_errorstate_raise_error_t")]
            pub unitytls_errorstate_raise_error_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_errorstate_raise_error_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_free_t")]
            pub unitytls_key_free_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_key_free_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_get_ref_t")]
            pub unitytls_key_get_ref_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_key_get_ref_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_parse_der_t")]
            pub unitytls_key_parse_der_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_key_parse_der_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_parse_pem_t")]
            pub unitytls_key_parse_pem_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_key_parse_pem_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_random_generate_bytes_t")]
            pub unitytls_random_generate_bytes_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_random_generate_bytes_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_create_client_t")]
            pub unitytls_tlsctx_create_client_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_create_client_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_create_server_t")]
            pub unitytls_tlsctx_create_server_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_create_server_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_free_t")]
            pub unitytls_tlsctx_free_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_free_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_get_ciphersuite_t")]
            pub unitytls_tlsctx_get_ciphersuite_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_get_ciphersuite_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_get_protocol_t")]
            pub unitytls_tlsctx_get_protocol_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_get_protocol_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_notify_close_t")]
            pub unitytls_tlsctx_notify_close_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_notify_close_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_process_handshake_t")]
            pub unitytls_tlsctx_process_handshake_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_process_handshake_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_read_t")]
            pub unitytls_tlsctx_read_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_read_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_server_require_client_authentication_t")]
            pub unitytls_tlsctx_server_require_client_authentication_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_server_require_client_authentication_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_certificate_callback_t")]
            pub unitytls_tlsctx_set_certificate_callback_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_certificate_callback_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_supported_ciphersuites_t")]
            pub unitytls_tlsctx_set_supported_ciphersuites_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_supported_ciphersuites_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_trace_callback_t")]
            pub unitytls_tlsctx_set_trace_callback_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_trace_callback_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_trace_level_t")]
            pub unitytls_tlsctx_set_trace_level_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_trace_level_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_x509verify_callback_t")]
            pub unitytls_tlsctx_set_x509verify_callback_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_x509verify_callback_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_write_t")]
            pub unitytls_tlsctx_write_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_tlsctx_write_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509_export_der_t")]
            pub unitytls_x509_export_der_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509_export_der_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_append_der_t")]
            pub unitytls_x509list_append_der_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_append_der_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_append_t")]
            pub unitytls_x509list_append_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_append_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_create_t")]
            pub unitytls_x509list_create_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_create_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_free_t")]
            pub unitytls_x509list_free_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_free_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_get_ref_t")]
            pub unitytls_x509list_get_ref_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_get_ref_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_get_x509_t")]
            pub unitytls_x509list_get_x509_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509list_get_x509_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_default_ca_t")]
            pub unitytls_x509verify_default_ca_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509verify_default_ca_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_explicit_ca_t")]
            pub unitytls_x509verify_explicit_ca_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509verify_explicit_ca_t;
            #[cfg(feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_result_to_string_t")]
            pub unitytls_x509verify_result_to_string_t = crate::Mono::Unity::UnityTls_unitytls_interface_struct_unitytls_x509verify_result_to_string_t;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_errorstate_create_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_errorstate_create_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_errorstate_create_t")]
    class UnityTls_unitytls_interface_struct_unitytls_errorstate_create_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke() -> crate::Mono::Unity::UnityTls_unitytls_errorstate;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_errorstate_raise_error_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_errorstate_raise_error_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_errorstate_raise_error_t")]
    class UnityTls_unitytls_interface_struct_unitytls_errorstate_raise_error_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(errorState: __il::Gc<__il::Il2CppObject>, errorCode: crate::Mono::Unity::UnityTls_unitytls_error_code);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_free_t")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_key_free_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_free_t")]
    class UnityTls_unitytls_interface_struct_unitytls_key_free_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(key: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_get_ref_t")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_key_get_ref_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_get_ref_t")]
    class UnityTls_unitytls_interface_struct_unitytls_key_get_ref_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(key: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_key_ref;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_parse_der_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_key_parse_der_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_parse_der_t")]
    class UnityTls_unitytls_interface_struct_unitytls_key_parse_der_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, password: __il::Gc<__il::Il2CppObject>, passwordLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_parse_pem_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_key_parse_pem_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_key_parse_pem_t")]
    class UnityTls_unitytls_interface_struct_unitytls_key_parse_pem_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, password: __il::Gc<__il::Il2CppObject>, passwordLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_random_generate_bytes_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_random_generate_bytes_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_random_generate_bytes_t")]
    class UnityTls_unitytls_interface_struct_unitytls_random_generate_bytes_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_create_client_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_create_client_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_create_client_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_create_client_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(supportedProtocols: crate::Mono::Unity::UnityTls_unitytls_tlsctx_protocolrange, callbacks: crate::Mono::Unity::UnityTls_unitytls_tlsctx_callbacks, cn: __il::Gc<__il::Il2CppObject>, cnLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_create_server_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_create_server_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_create_server_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_create_server_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(supportedProtocols: crate::Mono::Unity::UnityTls_unitytls_tlsctx_protocolrange, callbacks: crate::Mono::Unity::UnityTls_unitytls_tlsctx_callbacks, certChain: u64, leafCertificateKey: u64, errorState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_free_t")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_free_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_free_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_free_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_get_ciphersuite_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_get_ciphersuite_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_get_ciphersuite_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_get_ciphersuite_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_ciphersuite;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_get_protocol_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_get_protocol_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_get_protocol_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_get_protocol_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_protocol;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_notify_close_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_notify_close_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_notify_close_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_notify_close_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_process_handshake_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_process_handshake_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_process_handshake_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_process_handshake_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509verify_result;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_read_t")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_read_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_read_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_read_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_server_require_client_authentication_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_server_require_client_authentication_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_server_require_client_authentication_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_server_require_client_authentication_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, clientAuthCAList: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_certificate_callback_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_set_certificate_callback_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_certificate_callback_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_certificate_callback_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, cb: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_certificate_callback>, userData: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_supported_ciphersuites_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_set_supported_ciphersuites_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_supported_ciphersuites_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_supported_ciphersuites_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, supportedCiphersuites: __il::Gc<__il::Il2CppObject>, supportedCiphersuitesLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_trace_callback_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_set_trace_callback_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_trace_callback_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_trace_callback_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, cb: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_trace_callback>, userData: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_trace_level_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_set_trace_level_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_trace_level_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_trace_level_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, level: crate::Mono::Unity::UnityTls_unitytls_log_level);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_x509verify_callback_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_set_x509verify_callback_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_set_x509verify_callback_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_set_x509verify_callback_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, cb: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_x509verify_callback>, userData: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_write_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_tlsctx_write_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_tlsctx_write_t")]
    class UnityTls_unitytls_interface_struct_unitytls_tlsctx_write_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ctx: __il::Gc<__il::Il2CppObject>, data: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509_export_der_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509_export_der_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509_export_der_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509_export_der_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(cert: crate::Mono::Unity::UnityTls_unitytls_x509_ref, buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_append_der_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509list_append_der_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_append_der_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509list_append_der_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(list: __il::Gc<__il::Il2CppObject>, buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_append_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509list_append_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_append_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509list_append_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(list: __il::Gc<__il::Il2CppObject>, cert: crate::Mono::Unity::UnityTls_unitytls_x509_ref, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_create_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509list_create_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_create_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509list_create_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(errorState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_free_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509list_free_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_free_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509list_free_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(list: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_get_ref_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509list_get_ref_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_get_ref_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509list_get_ref_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(list: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509list_ref;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_get_x509_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509list_get_x509_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509list_get_x509_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509list_get_x509_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(list: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, index: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509_ref;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_default_ca_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509verify_default_ca_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_default_ca_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509verify_default_ca_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(chain: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, cn: __il::Gc<__il::Il2CppObject>, cnLen: crate::System::IntPtr, cb: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_x509verify_callback>, userData: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509verify_result;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_explicit_ca_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509verify_explicit_ca_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_explicit_ca_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509verify_explicit_ca_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(chain: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, trustCA: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, cn: __il::Gc<__il::Il2CppObject>, cnLen: crate::System::IntPtr, cb: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_x509verify_callback>, userData: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509verify_result;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_result_to_string_t"
)]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_interface_struct/unitytls_x509verify_result_to_string_t", feature = "Mono+Unity+UnityTls+unitytls_interface_struct+unitytls_x509verify_result_to_string_t")]
    class UnityTls_unitytls_interface_struct_unitytls_x509verify_result_to_string_t: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(v: crate::Mono::Unity::UnityTls_unitytls_x509verify_result) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_key")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_key", feature = "Mono+Unity+UnityTls+unitytls_key")]
    struct UnityTls_unitytls_key, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_key_ref")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_key_ref", feature = "Mono+Unity+UnityTls+unitytls_key_ref")]
    struct UnityTls_unitytls_key_ref {
        fields {
            pub handle: u64,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_log_level")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_log_level")]
    enum UnityTls_unitytls_log_level: u32 {
        UNITYTLS_LOGLEVEL_FATAL = 0u32,
        UNITYTLS_LOGLEVEL_ERROR = 1u32,
        UNITYTLS_LOGLEVEL_WARN = 2u32,
        UNITYTLS_LOGLEVEL_INFO = 3u32,
        UNITYTLS_LOGLEVEL_DEBUG = 4u32,
        UNITYTLS_LOGLEVEL_MAX = 5u32,
        ;
        UNITYTLS_LOGLEVEL_MIN = UNITYTLS_LOGLEVEL_FATAL,
        UNITYTLS_LOGLEVEL_TRACE = UNITYTLS_LOGLEVEL_MAX,
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_protocol")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_protocol")]
    enum UnityTls_unitytls_protocol: u32 {
        UNITYTLS_PROTOCOL_TLS_1_0 = 0u32,
        UNITYTLS_PROTOCOL_TLS_1_1 = 1u32,
        UNITYTLS_PROTOCOL_TLS_1_2 = 2u32,
        UNITYTLS_PROTOCOL_INVALID = 3u32,
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_tlsctx")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_tlsctx", feature = "Mono+Unity+UnityTls+unitytls_tlsctx")]
    struct UnityTls_unitytls_tlsctx, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_tlsctx_callbacks")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_tlsctx_callbacks", feature = "Mono+Unity+UnityTls+unitytls_tlsctx_callbacks")]
    struct UnityTls_unitytls_tlsctx_callbacks {
        fields {
            pub read: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_read_callback>,
            pub write: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_write_callback>,
            pub data: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_tlsctx_certificate_callback")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_tlsctx_certificate_callback", feature = "Mono+Unity+UnityTls+unitytls_tlsctx_certificate_callback")]
    class UnityTls_unitytls_tlsctx_certificate_callback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(userData: __il::Gc<__il::Il2CppObject>, ctx: __il::Gc<__il::Il2CppObject>, cn: __il::Gc<__il::Il2CppObject>, cnLen: crate::System::IntPtr, caList: __il::Gc<__il::Il2CppObject>, caListLen: crate::System::IntPtr, chain: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_tlsctx_protocolrange")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_tlsctx_protocolrange", feature = "Mono+Unity+UnityTls+unitytls_tlsctx_protocolrange")]
    struct UnityTls_unitytls_tlsctx_protocolrange {
        fields {
            pub min: crate::Mono::Unity::UnityTls_unitytls_protocol,
            pub max: crate::Mono::Unity::UnityTls_unitytls_protocol,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_tlsctx_read_callback")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_tlsctx_read_callback", feature = "Mono+Unity+UnityTls+unitytls_tlsctx_read_callback")]
    class UnityTls_unitytls_tlsctx_read_callback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(userData: __il::Gc<__il::Il2CppObject>, buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_tlsctx_trace_callback")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_tlsctx_trace_callback", feature = "Mono+Unity+UnityTls+unitytls_tlsctx_trace_callback")]
    class UnityTls_unitytls_tlsctx_trace_callback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(userData: __il::Gc<__il::Il2CppObject>, ctx: __il::Gc<__il::Il2CppObject>, traceMessage: __il::Gc<__il::Il2CppObject>, traceMessageLen: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_tlsctx_write_callback")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_tlsctx_write_callback", feature = "Mono+Unity+UnityTls+unitytls_tlsctx_write_callback")]
    class UnityTls_unitytls_tlsctx_write_callback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(userData: __il::Gc<__il::Il2CppObject>, data: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_tlsctx_x509verify_callback")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_tlsctx_x509verify_callback", feature = "Mono+Unity+UnityTls+unitytls_tlsctx_x509verify_callback")]
    class UnityTls_unitytls_tlsctx_x509verify_callback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(userData: __il::Gc<__il::Il2CppObject>, chain: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509verify_result;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_x509_ref")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_x509_ref", feature = "Mono+Unity+UnityTls+unitytls_x509_ref")]
    struct UnityTls_unitytls_x509_ref {
        fields {
            pub handle: u64,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_x509list")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_x509list", feature = "Mono+Unity+UnityTls+unitytls_x509list")]
    struct UnityTls_unitytls_x509list, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_x509list_ref")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_x509list_ref", feature = "Mono+Unity+UnityTls+unitytls_x509list_ref")]
    struct UnityTls_unitytls_x509list_ref {
        fields {
            pub handle: u64,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_x509name")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_x509name", feature = "Mono+Unity+UnityTls+unitytls_x509name")]
    struct UnityTls_unitytls_x509name, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_x509verify_callback")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_x509verify_callback", feature = "Mono+Unity+UnityTls+unitytls_x509verify_callback")]
    class UnityTls_unitytls_x509verify_callback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(userData: __il::Gc<__il::Il2CppObject>, cert: crate::Mono::Unity::UnityTls_unitytls_x509_ref, result: crate::Mono::Unity::UnityTls_unitytls_x509verify_result, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509verify_result;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Unity+UnityTls+unitytls_x509verify_result")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTls/unitytls_x509verify_result")]
    enum UnityTls_unitytls_x509verify_result: u32 {
        UNITYTLS_X509VERIFY_SUCCESS = 0u32,
        UNITYTLS_X509VERIFY_FLAG_EXPIRED = 1u32,
        UNITYTLS_X509VERIFY_FLAG_REVOKED = 2u32,
        UNITYTLS_X509VERIFY_FLAG_CN_MISMATCH = 4u32,
        UNITYTLS_X509VERIFY_FLAG_NOT_TRUSTED = 8u32,
        UNITYTLS_X509VERIFY_FLAG_BADCRL_NOT_TRUSTED = 16u32,
        UNITYTLS_X509VERIFY_FLAG_BADCRL_EXPIRED = 32u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_MISSING = 64u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_SKIP_VERIFY = 128u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_OTHER = 256u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_FUTURE = 512u32,
        UNITYTLS_X509VERIFY_FLAG_BADCRL_FUTURE = 1024u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_KEY_USAGE = 2048u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_EXT_KEY_USAGE = 4096u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_NS_CERT_TYPE = 8192u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_BAD_MD = 16384u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_BAD_PK = 32768u32,
        UNITYTLS_X509VERIFY_FLAG_BADCERT_BAD_KEY = 65536u32,
        UNITYTLS_X509VERIFY_FLAG_BADCRL_BAD_MD = 131072u32,
        UNITYTLS_X509VERIFY_FLAG_BADCRL_BAD_PK = 262144u32,
        UNITYTLS_X509VERIFY_FLAG_BADCRL_BAD_KEY = 524288u32,
        UNITYTLS_X509VERIFY_FLAG_USER_ERROR5 = 1048576u32,
        UNITYTLS_X509VERIFY_FLAG_USER_ERROR6 = 2097152u32,
        UNITYTLS_X509VERIFY_FLAG_USER_ERROR7 = 4194304u32,
        UNITYTLS_X509VERIFY_FLAG_USER_ERROR8 = 8388608u32,
        UNITYTLS_X509VERIFY_FLAG_UNKNOWN_ERROR = 134217728u32,
        UNITYTLS_X509VERIFY_NOT_DONE = 2147483648u32,
        UNITYTLS_X509VERIFY_FATAL_ERROR = 4294967295u32,
        ;
        UNITYTLS_X509VERIFY_FLAG_USER_ERROR1 = UNITYTLS_X509VERIFY_FLAG_BADCERT_BAD_KEY,
        UNITYTLS_X509VERIFY_FLAG_USER_ERROR2 = UNITYTLS_X509VERIFY_FLAG_BADCRL_BAD_MD,
        UNITYTLS_X509VERIFY_FLAG_USER_ERROR3 = UNITYTLS_X509VERIFY_FLAG_BADCRL_BAD_PK,
        UNITYTLS_X509VERIFY_FLAG_USER_ERROR4 = UNITYTLS_X509VERIFY_FLAG_BADCRL_BAD_KEY,
    }
}
