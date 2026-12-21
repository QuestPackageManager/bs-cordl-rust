use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlUrlResolver")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlUrlResolver", feature = "System+Xml+XmlUrlResolver")]
    class XmlUrlResolver: crate::System::Xml::XmlResolver {
        fields {
            pub _credentials: __il::Gc<crate::System::Net::ICredentials>,
            pub _proxy: __il::Gc<crate::System::Net::IWebProxy>,
            pub _cachePolicy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>,
        }
        methods {
            virtual(4) fn GetEntity(absoluteUri: __il::Gc<crate::System::Uri>, role: __il::Gc<__il::Il2CppString>, ofObjectToReturn: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn GetEntityAsync(absoluteUri: __il::Gc<crate::System::Uri>, role: __il::Gc<__il::Il2CppString>, ofObjectToReturn: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New();
            virtual(5) fn ResolveUri(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Uri>;
            inst fn _ctor() = ".ctor";
            static fn get_DownloadManager() -> __il::Gc<crate::System::Xml::XmlDownloadManager>;
        }
    }
}
