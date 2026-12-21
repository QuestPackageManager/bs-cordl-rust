use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebHeaderCollectionType")]
cordl_type! {
    #[il2cpp("System.Net", "WebHeaderCollectionType")]
    enum WebHeaderCollectionType: u16 {
        FileWebRequest = 9u16,
        FileWebResponse = 10u16,
        FtpWebRequest = 7u16,
        FtpWebResponse = 8u16,
        HttpListenerRequest = 5u16,
        HttpListenerResponse = 6u16,
        HttpWebRequest = 3u16,
        HttpWebResponse = 4u16,
        Unknown = 0u16,
        WebRequest = 1u16,
        WebResponse = 2u16,
    }
}
