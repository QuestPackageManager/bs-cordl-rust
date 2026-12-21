use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SchemaFormat")]
cordl_type! {
    #[il2cpp("System.Data", "SchemaFormat")]
    enum SchemaFormat: i32 {
        Public = 1i32,
        Remoting = 2i32,
        RemotingSkipSchema = 4i32,
        WebService = 3i32,
        WebServiceSkipSchema = 5i32,
    }
}
