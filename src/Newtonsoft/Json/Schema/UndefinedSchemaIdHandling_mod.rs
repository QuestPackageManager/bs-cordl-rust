use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+UndefinedSchemaIdHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "UndefinedSchemaIdHandling")]
    enum UndefinedSchemaIdHandling: i32 {
        None = 0i32,
        UseAssemblyQualifiedName = 2i32,
        UseTypeName = 1i32,
    }
}
