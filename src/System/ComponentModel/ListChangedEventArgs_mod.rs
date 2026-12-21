use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ListChangedEventArgs")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ListChangedEventArgs", feature = "System+ComponentModel+ListChangedEventArgs")]
    class ListChangedEventArgs: crate::System::EventArgs {
        fields {
            pub _ListChangedType_k__BackingField: crate::System::ComponentModel::ListChangedType,
            pub _NewIndex_k__BackingField: i32,
            pub _OldIndex_k__BackingField: i32,
            pub _PropertyDescriptor_k__BackingField: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>,
        }
        methods {
            ctor fn New_PropertyDescriptor2(listChangedType: crate::System::ComponentModel::ListChangedType, propDesc: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            ctor fn New_i32_0(listChangedType: crate::System::ComponentModel::ListChangedType, newIndex: i32);
            ctor fn New_i32_PropertyDescriptor1(listChangedType: crate::System::ComponentModel::ListChangedType, newIndex: i32, propDesc: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            ctor fn New_i32_i32_3(listChangedType: crate::System::ComponentModel::ListChangedType, newIndex: i32, oldIndex: i32);
            inst fn _ctor_PropertyDescriptor2(listChangedType: crate::System::ComponentModel::ListChangedType, propDesc: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) = ".ctor";
            inst fn _ctor_i32_0(listChangedType: crate::System::ComponentModel::ListChangedType, newIndex: i32) = ".ctor";
            inst fn _ctor_i32_PropertyDescriptor1(listChangedType: crate::System::ComponentModel::ListChangedType, newIndex: i32, propDesc: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) = ".ctor";
            inst fn _ctor_i32_i32_3(listChangedType: crate::System::ComponentModel::ListChangedType, newIndex: i32, oldIndex: i32) = ".ctor";
            inst fn get_ListChangedType() -> crate::System::ComponentModel::ListChangedType;
            inst fn get_NewIndex() -> i32;
            inst fn get_OldIndex() -> i32;
        }
    }
}
