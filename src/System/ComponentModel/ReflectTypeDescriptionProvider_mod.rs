use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ReflectTypeDescriptionProvider")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ReflectTypeDescriptionProvider", feature = "System+ComponentModel+ReflectTypeDescriptionProvider")]
    class ReflectTypeDescriptionProvider: crate::System::ComponentModel::TypeDescriptionProvider {
        fields {
            pub _typeData: __il::Gc<crate::System::Collections::Hashtable>,
        }
        types {
            #[cfg(feature = "System+ComponentModel+ReflectTypeDescriptionProvider+ReflectedTypeData")]
            pub ReflectedTypeData = crate::System::ComponentModel::ReflectTypeDescriptionProvider_ReflectedTypeData;
        }
        methods {
            virtual(4) fn CreateInstance_IServiceProvider_Il2CppArray_Il2CppArray0(provider: __il::Gc<crate::System::IServiceProvider>, objectType: __il::Gc<crate::System::Type>, argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            static fn CreateInstance_Type1(objectType: __il::Gc<crate::System::Type>, callingType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            inst fn GetAttributes(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            virtual(5) fn GetCache(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn GetClassName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetComponentName(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetConverter(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
            inst fn GetDefaultEvent(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::EventDescriptor>;
            inst fn GetDefaultProperty(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            inst fn GetEditor(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>, editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetEditorTable(editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn GetEvents(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection>;
            inst fn GetExtendedAttributes(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            inst fn GetExtendedClassName(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetExtendedComponentName(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetExtendedConverter(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
            inst fn GetExtendedDefaultEvent(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::EventDescriptor>;
            inst fn GetExtendedDefaultProperty(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            inst fn GetExtendedEditor(instance: __il::Gc<__il::Il2CppObject>, editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetExtendedEvents(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection>;
            inst fn GetExtendedProperties(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            inst fn GetExtendedPropertyOwner(instance: __il::Gc<__il::Il2CppObject>, pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn GetExtendedTypeDescriptor(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>;
            virtual(7) fn GetExtenderProviders(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::IExtenderProvider>>>;
            static fn GetExtenders(components: __il::Gc<crate::System::Collections::ICollection>, instance: __il::Gc<__il::Il2CppObject>, cache: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::IExtenderProvider>>>;
            inst fn GetProperties(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            inst fn GetPropertyOwner(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>, pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn GetReflectionType(objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type>;
            inst fn GetTypeData(_cordl_type: __il::Gc<crate::System::Type>, createIfNeeded: bool) -> __il::Gc<crate::System::ComponentModel::ReflectTypeDescriptionProvider_ReflectedTypeData>;
            virtual(9) fn GetTypeDescriptor(objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>;
            static fn GetTypeFromName(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn IsPopulated(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            static fn ReflectGetAttributes_MemberInfo1(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "ReflectGetAttributes";
            static fn ReflectGetAttributes_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "ReflectGetAttributes";
            static fn ReflectGetEvents(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::EventDescriptor>>>;
            static fn ReflectGetExtendedProperties(provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>;
            static fn ReflectGetProperties(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>;
            inst fn Refresh(_cordl_type: __il::Gc<crate::System::Type>);
            static fn SearchIntrinsicTable(table: __il::Gc<crate::System::Collections::Hashtable>, callingType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            static fn get_IntrinsicTypeConverters() -> __il::Gc<crate::System::Collections::Hashtable>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+ReflectTypeDescriptionProvider+ReflectedTypeData"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ReflectTypeDescriptionProvider/ReflectedTypeData", feature = "System+ComponentModel+ReflectTypeDescriptionProvider+ReflectedTypeData")]
    class ReflectTypeDescriptionProvider_ReflectedTypeData: __il::Il2CppObject {
        fields {
            pub _type: __il::Gc<crate::System::Type>,
            pub _attributes: __il::Gc<crate::System::ComponentModel::AttributeCollection>,
            pub _events: __il::Gc<crate::System::ComponentModel::EventDescriptorCollection>,
            pub _properties: __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>,
            pub _converter: __il::Gc<crate::System::ComponentModel::TypeConverter>,
            pub _editors: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _editorTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _editorCount: i32,
        }
        methods {
            inst fn GetAttributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            inst fn GetClassName(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetComponentName(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetConverter(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
            inst fn GetDefaultEvent(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::EventDescriptor>;
            inst fn GetDefaultProperty(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            inst fn GetEditor(instance: __il::Gc<__il::Il2CppObject>, editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetEditorAttribute(attributes: __il::Gc<crate::System::ComponentModel::AttributeCollection>, editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::EditorAttribute>;
            inst fn GetEvents() -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection>;
            inst fn GetProperties() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            inst fn GetTypeFromName(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn Refresh();
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_IsPopulated() -> bool;
        }
    }
}
