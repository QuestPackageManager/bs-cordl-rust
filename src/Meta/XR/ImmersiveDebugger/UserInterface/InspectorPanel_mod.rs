use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+InspectorPanel")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "InspectorPanel", feature = "Meta+XR+ImmersiveDebugger+UserInterface+InspectorPanel")]
    class InspectorPanel: crate::Meta::XR::ImmersiveDebugger::UserInterface::DebugPanel, marker = UnityObject {
        implements {
            crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel,
        }
        fields {
            pub _scrollView: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>,
            pub _categoryScrollView: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>,
            pub _hierarchyScrollView: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>,
            pub _registries: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Meta::XR::ImmersiveDebugger::Manager::Category, __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Inspector>>>>>>>,
            pub _categories: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Meta::XR::ImmersiveDebugger::Manager::Category, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::CategoryButton>>>,
            pub _items: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::HierarchyItemButton>>>,
            pub _selectedCategory: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::CategoryButton>,
            pub _selectedItem: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::HierarchyItemButton>,
            pub _categoryBackground: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _currentPosition: crate::UnityEngine::Vector3,
            pub _targetPosition: crate::UnityEngine::Vector3,
            pub _lerpSpeed: f32,
            pub _lerpCompleted: bool,
            pub _categoryBackgroundImageStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
            pub _debugInterface: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::DebugInterface>,
            pub _buttonsAnchor: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _selectedModeTitle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _hierarchyIcon: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _categoriesIcon: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _categoryDiv: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
        }
        methods {
            inst fn ComputeIdealPreviousItem(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>;
            inst fn FoldItem(button: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::HierarchyItemButton>);
            inst fn GetCategoryButton(category: crate::Meta::XR::ImmersiveDebugger::Manager::Category, create: bool) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::CategoryButton>;
            inst fn GetHierarchyItemButton(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>, create: bool) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::HierarchyItemButton>;
            inst fn GetInspector(instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, category: crate::Meta::XR::ImmersiveDebugger::Manager::Category) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IInspector>;
            inst fn GetInspectorInternal(instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, category: crate::Meta::XR::ImmersiveDebugger::Manager::Category, createRegistries: bool, registry: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Inspector>>>>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Inspector>;
            ctor fn New();
            virtual(4) fn OnTransparencyChanged();
            inst fn RegisterControl(buttonName: __il::Gc<__il::Il2CppString>, icon: __il::Gc<crate::UnityEngine::Texture2D>, style: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>, callback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>;
            inst fn RegisterInspector(instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, category: crate::Meta::XR::ImmersiveDebugger::Manager::Category) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IInspector>;
            inst fn RemoveInspector(category: crate::Meta::XR::ImmersiveDebugger::Manager::Category, inspector: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Inspector>);
            inst fn SelectCategory(category: crate::Meta::XR::ImmersiveDebugger::Manager::Category);
            inst fn SelectCategoryButton(categoryButton: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::CategoryButton>);
            inst fn SelectCategoryMode();
            inst fn SelectHierarchyItemButton(button: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::HierarchyItemButton>);
            inst fn SelectHierarchyMode();
            inst fn SelectItem(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>);
            inst fn SetPanelPosition(distanceOption: crate::Meta::XR::ImmersiveDebugger::RuntimeSettings_DistanceOption, skipAnimation: bool);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn ToggleFoldItem(button: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::HierarchyItemButton>);
            inst fn TryRemoveHierarchyItemButton(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>);
            inst fn UnfoldItem(button: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::HierarchyItemButton>);
            inst fn UnregisterInspector(instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, category: crate::Meta::XR::ImmersiveDebugger::Manager::Category, allCategories: bool);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_CategoryFlex() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>;
            inst fn get_Flex() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>;
            inst fn get_HierarchyFlex() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>;
            inst fn get_ScrollView() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>;
            inst fn set_CategoryBackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
        }
    }
}
