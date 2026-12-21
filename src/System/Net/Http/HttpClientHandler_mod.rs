use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpClientHandler")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpClientHandler", feature = "System+Net+Http+HttpClientHandler")]
    class HttpClientHandler: crate::System::Net::Http::HttpMessageHandler {
        fields {
            pub _delegatingHandler: __il::Gc<crate::System::Net::Http::IMonoHttpClientHandler>,
            pub _clientCertificateOptions: crate::System::Net::Http::ClientCertificateOption,
        }
        methods {
            static fn CreateDefaultHandler() -> __il::Gc<crate::System::Net::Http::IMonoHttpClientHandler>;
            virtual(5) fn Dispose(disposing: bool);
            ctor fn New_0();
            ctor fn New_IMonoHttpClientHandler1(handler: __il::Gc<crate::System::Net::Http::IMonoHttpClientHandler>);
            virtual(6) fn SendAsync(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            inst fn SetWebRequestTimeout(timeout: crate::System::TimeSpan);
            inst fn ThrowForModifiedManagedSslOptionsIfStarted();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IMonoHttpClientHandler1(handler: __il::Gc<crate::System::Net::Http::IMonoHttpClientHandler>) = ".ctor";
            inst fn _set_ClientCertificateOptions_b__23_0(sender: __il::Gc<__il::Il2CppObject>, targetHost: __il::Gc<__il::Il2CppString>, localCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, remoteCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, acceptableIssuers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate> = "<set_ClientCertificateOptions>b__23_0";
            inst fn get_ClientCertificateOptions() -> crate::System::Net::Http::ClientCertificateOption;
            inst fn get_ClientCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>;
            inst fn set_AllowAutoRedirect(value: bool);
            inst fn set_ClientCertificateOptions(value: crate::System::Net::Http::ClientCertificateOption);
            inst fn set_UseProxy(value: bool);
        }
    }
}
