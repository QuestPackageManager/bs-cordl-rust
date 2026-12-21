use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataTableTypeConverter")]
cordl_type! {
    #[il2cpp("System.Data", "DataTableTypeConverter", feature = "System+Data+DataTableTypeConverter")]
    class DataTableTypeConverter: crate::System::ComponentModel::ReferenceConverter {
        methods {
            virtual(11) fn GetPropertiesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
