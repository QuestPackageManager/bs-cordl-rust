use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDownloadManager")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDownloadManager", feature = "System+Xml+XmlDownloadManager")]
    class XmlDownloadManager: __il::Il2CppObject {
        fields {
            pub connections: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            inst fn GetNonFileStream(uri: __il::Gc<crate::System::Uri>, credentials: __il::Gc<crate::System::Net::ICredentials>, proxy: __il::Gc<crate::System::Net::IWebProxy>, cachePolicy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>) -> __il::Gc<crate::System::IO::Stream>;
            inst fn GetNonFileStreamAsync(uri: __il::Gc<crate::System::Uri>, credentials: __il::Gc<crate::System::Net::ICredentials>, proxy: __il::Gc<crate::System::Net::IWebProxy>, cachePolicy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            inst fn GetStream(uri: __il::Gc<crate::System::Uri>, credentials: __il::Gc<crate::System::Net::ICredentials>, proxy: __il::Gc<crate::System::Net::IWebProxy>, cachePolicy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>) -> __il::Gc<crate::System::IO::Stream>;
            inst fn GetStreamAsync(uri: __il::Gc<crate::System::Uri>, credentials: __il::Gc<crate::System::Net::ICredentials>, proxy: __il::Gc<crate::System::Net::IWebProxy>, cachePolicy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            ctor fn New();
            inst fn Remove(host: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
