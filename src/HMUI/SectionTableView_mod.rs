use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+SectionTableView")]
cordl_type! {
    #[il2cpp("HMUI", "SectionTableView", feature = "HMUI+SectionTableView")]
    class SectionTableView: crate::HMUI::TableView, fields_at = 0xc2, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _unfoldSectionsByDefault: bool,
            pub didSelectRowInSectionEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::SectionTableView>, i32, i32>>,
            pub didSelectHeaderEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SectionTableView>, i32>>,
            pub _dataSource: __il::Gc<crate::HMUI::SectionTableView_IDataSource>,
            pub _sections: __il::Gc<__il::Il2CppArray<crate::HMUI::SectionTableView_Section>>,
        }
        types {
            #[cfg(feature = "HMUI+SectionTableView+IDataSource")]
            IDataSource = crate::HMUI::SectionTableView_IDataSource;
            #[cfg(feature = "HMUI+SectionTableView+Section")]
            pub Section = crate::HMUI::SectionTableView_Section;
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, baseRow: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            virtual(12) fn DidSelectCellWithIdx(baseRow: i32);
            inst fn FoldAll();
            inst fn FoldSection(section: i32);
            inst fn IsSectionUnfolded(section: i32) -> bool;
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            virtual(15) fn ReloadData_0() = "ReloadData";
            inst fn ReloadData__cordl_bool1(resetFoldState: bool) = "ReloadData";
            inst fn ScrollToRow(section: i32, row: i32, scrollPositionType: crate::HMUI::TableView_ScrollPositionType, animated: bool);
            inst fn SectionAndRowForBaseRow(baseRow: i32, section: __il::ByRefMut<i32>, row: __il::ByRefMut<i32>, isSectionHeader: __il::ByRefMut<bool>);
            inst fn UnfoldAllSections();
            inst fn UnfoldSection(section: i32);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectHeaderEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SectionTableView>, i32>>);
            inst fn add_didSelectRowInSectionEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::SectionTableView>, i32, i32>>);
            inst fn get_dataSource() -> __il::Gc<crate::HMUI::SectionTableView_IDataSource>;
            inst fn remove_didSelectHeaderEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SectionTableView>, i32>>);
            inst fn remove_didSelectRowInSectionEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::SectionTableView>, i32, i32>>);
            inst fn set_dataSource(value: __il::Gc<crate::HMUI::SectionTableView_IDataSource>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+SectionTableView+IDataSource")]
cordl_type! {
    #[il2cpp("HMUI", "SectionTableView/IDataSource", feature = "HMUI+SectionTableView+IDataSource")]
    interface SectionTableView_IDataSource, contract = SectionTableView_IDataSource_Methods {
        methods {
            virtual(4) fn CellForRowInSection(section: i32, row: i32) -> __il::Gc<crate::HMUI::TableCell>;
            virtual(3) fn CellForSectionHeader(section: i32, unfolded: bool) -> __il::Gc<crate::HMUI::TableCell>;
            virtual(2) fn NumberOfRowsInSection(section: i32) -> i32;
            virtual(1) fn NumberOfSections() -> i32;
            virtual(0) fn RowHeight() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+SectionTableView+Section")]
cordl_type! {
    #[il2cpp("HMUI", "SectionTableView/Section", feature = "HMUI+SectionTableView+Section")]
    struct SectionTableView_Section {
        fields {
            pub unfolded: bool,
            pub startBaseRow: i32,
            pub numberOfBaseRows: i32,
        }
    }
}
