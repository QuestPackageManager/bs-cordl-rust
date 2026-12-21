use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataSourceContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataSourceContext", feature = "UnityEngine+UIElements+DataSourceContext")]
    struct DataSourceContext {
        fields {
            pub _dataSource_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _dataSourcePath_k__BackingField: crate::Unity::Properties::PropertyPath,
        }
        methods {
            inst fn _ctor(dataSource: __il::Gc<__il::Il2CppObject>, dataSourcePath: __il::ByRef<crate::Unity::Properties::PropertyPath>) = ".ctor";
            inst fn get_dataSource() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_dataSourcePath() -> crate::Unity::Properties::PropertyPath;
        }
    }
}
