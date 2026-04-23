#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    scs_entry: ScsEntry,
    dwt_entry: DwtEntry,
    fpb_entry: FpbEntry,
    itm_entry: ItmEntry,
    tpiu_entry: TpiuEntry,
    etm_entry: EtmEntry,
    cti_entry: CtiEntry,
    mtb_entry: MtbEntry,
    end_marker: EndMarker,
    _reserved9: [u8; 0x0fa8],
    system_access_entry: SystemAccessEntry,
    pidr4: Pidr4,
    pidr5: Pidr5,
    pidr6: Pidr6,
    pidr7: Pidr7,
    pidr0: Pidr0,
    pidr1: Pidr1,
    pidr2: Pidr2,
    pidr3: Pidr3,
    cidr0: Cidr0,
    cidr1: Cidr1,
    cidr2: Cidr2,
    cidr3: Cidr3,
}
impl RegisterBlock {
    #[doc = "0x00 - SCS component"]
    #[inline(always)]
    pub const fn scs_entry(&self) -> &ScsEntry {
        &self.scs_entry
    }
    #[doc = "0x04 - Data watchpoint unit"]
    #[inline(always)]
    pub const fn dwt_entry(&self) -> &DwtEntry {
        &self.dwt_entry
    }
    #[doc = "0x08 - Flash Patch and Breakpoint unit"]
    #[inline(always)]
    pub const fn fpb_entry(&self) -> &FpbEntry {
        &self.fpb_entry
    }
    #[doc = "0x0c - never implemented"]
    #[inline(always)]
    pub const fn itm_entry(&self) -> &ItmEntry {
        &self.itm_entry
    }
    #[doc = "0x10 - Trace Port Interface unit"]
    #[inline(always)]
    pub const fn tpiu_entry(&self) -> &TpiuEntry {
        &self.tpiu_entry
    }
    #[doc = "0x14 - Embedded Trace Macrocell"]
    #[inline(always)]
    pub const fn etm_entry(&self) -> &EtmEntry {
        &self.etm_entry
    }
    #[doc = "0x18 - Cross Trigger Interface"]
    #[inline(always)]
    pub const fn cti_entry(&self) -> &CtiEntry {
        &self.cti_entry
    }
    #[doc = "0x1c - Micro Trace Buffer"]
    #[inline(always)]
    pub const fn mtb_entry(&self) -> &MtbEntry {
        &self.mtb_entry
    }
    #[doc = "0x20 - end of the rom for discovery"]
    #[inline(always)]
    pub const fn end_marker(&self) -> &EndMarker {
        &self.end_marker
    }
    #[doc = "0xfcc - SYSTEM ACCESS"]
    #[inline(always)]
    pub const fn system_access_entry(&self) -> &SystemAccessEntry {
        &self.system_access_entry
    }
    #[doc = "0xfd0 - CoreSight Periperal ID4"]
    #[inline(always)]
    pub const fn pidr4(&self) -> &Pidr4 {
        &self.pidr4
    }
    #[doc = "0xfd4 - CoreSight Periperal ID5"]
    #[inline(always)]
    pub const fn pidr5(&self) -> &Pidr5 {
        &self.pidr5
    }
    #[doc = "0xfd8 - CoreSight Periperal ID6"]
    #[inline(always)]
    pub const fn pidr6(&self) -> &Pidr6 {
        &self.pidr6
    }
    #[doc = "0xfdc - CoreSight Periperal ID7"]
    #[inline(always)]
    pub const fn pidr7(&self) -> &Pidr7 {
        &self.pidr7
    }
    #[doc = "0xfe0 - CoreSight Periperal ID0"]
    #[inline(always)]
    pub const fn pidr0(&self) -> &Pidr0 {
        &self.pidr0
    }
    #[doc = "0xfe4 - CoreSight Periperal ID1"]
    #[inline(always)]
    pub const fn pidr1(&self) -> &Pidr1 {
        &self.pidr1
    }
    #[doc = "0xfe8 - CoreSight Periperal ID2"]
    #[inline(always)]
    pub const fn pidr2(&self) -> &Pidr2 {
        &self.pidr2
    }
    #[doc = "0xfec - CoreSight Periperal ID3"]
    #[inline(always)]
    pub const fn pidr3(&self) -> &Pidr3 {
        &self.pidr3
    }
    #[doc = "0xff0 - CoreSight Component ID0"]
    #[inline(always)]
    pub const fn cidr0(&self) -> &Cidr0 {
        &self.cidr0
    }
    #[doc = "0xff4 - CoreSight Component ID1"]
    #[inline(always)]
    pub const fn cidr1(&self) -> &Cidr1 {
        &self.cidr1
    }
    #[doc = "0xff8 - CoreSight Component ID2"]
    #[inline(always)]
    pub const fn cidr2(&self) -> &Cidr2 {
        &self.cidr2
    }
    #[doc = "0xffc - CoreSight Component ID3"]
    #[inline(always)]
    pub const fn cidr3(&self) -> &Cidr3 {
        &self.cidr3
    }
}
#[doc = "SCS_ENTRY (rw) register accessor: SCS component\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`scs_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`scs_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@scs_entry`]
module"]
#[doc(alias = "SCS_ENTRY")]
pub type ScsEntry = crate::Reg<scs_entry::ScsEntrySpec>;
#[doc = "SCS component"]
pub mod scs_entry;
#[doc = "DWT_ENTRY (rw) register accessor: Data watchpoint unit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dwt_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dwt_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dwt_entry`]
module"]
#[doc(alias = "DWT_ENTRY")]
pub type DwtEntry = crate::Reg<dwt_entry::DwtEntrySpec>;
#[doc = "Data watchpoint unit"]
pub mod dwt_entry;
#[doc = "FPB_ENTRY (rw) register accessor: Flash Patch and Breakpoint unit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fpb_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fpb_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fpb_entry`]
module"]
#[doc(alias = "FPB_ENTRY")]
pub type FpbEntry = crate::Reg<fpb_entry::FpbEntrySpec>;
#[doc = "Flash Patch and Breakpoint unit"]
pub mod fpb_entry;
#[doc = "ITM_ENTRY (rw) register accessor: never implemented\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`itm_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`itm_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@itm_entry`]
module"]
#[doc(alias = "ITM_ENTRY")]
pub type ItmEntry = crate::Reg<itm_entry::ItmEntrySpec>;
#[doc = "never implemented"]
pub mod itm_entry;
#[doc = "TPIU_ENTRY (rw) register accessor: Trace Port Interface unit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tpiu_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tpiu_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tpiu_entry`]
module"]
#[doc(alias = "TPIU_ENTRY")]
pub type TpiuEntry = crate::Reg<tpiu_entry::TpiuEntrySpec>;
#[doc = "Trace Port Interface unit"]
pub mod tpiu_entry;
#[doc = "ETM_ENTRY (rw) register accessor: Embedded Trace Macrocell\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`etm_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`etm_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@etm_entry`]
module"]
#[doc(alias = "ETM_ENTRY")]
pub type EtmEntry = crate::Reg<etm_entry::EtmEntrySpec>;
#[doc = "Embedded Trace Macrocell"]
pub mod etm_entry;
#[doc = "CTI_ENTRY (rw) register accessor: Cross Trigger Interface\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cti_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cti_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cti_entry`]
module"]
#[doc(alias = "CTI_ENTRY")]
pub type CtiEntry = crate::Reg<cti_entry::CtiEntrySpec>;
#[doc = "Cross Trigger Interface"]
pub mod cti_entry;
#[doc = "MTB_ENTRY (rw) register accessor: Micro Trace Buffer\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mtb_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mtb_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mtb_entry`]
module"]
#[doc(alias = "MTB_ENTRY")]
pub type MtbEntry = crate::Reg<mtb_entry::MtbEntrySpec>;
#[doc = "Micro Trace Buffer"]
pub mod mtb_entry;
#[doc = "END_MARKER (rw) register accessor: end of the rom for discovery\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`end_marker::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`end_marker::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@end_marker`]
module"]
#[doc(alias = "END_MARKER")]
pub type EndMarker = crate::Reg<end_marker::EndMarkerSpec>;
#[doc = "end of the rom for discovery"]
pub mod end_marker;
#[doc = "SYSTEM_ACCESS_ENTRY (rw) register accessor: SYSTEM ACCESS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`system_access_entry::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`system_access_entry::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@system_access_entry`]
module"]
#[doc(alias = "SYSTEM_ACCESS_ENTRY")]
pub type SystemAccessEntry = crate::Reg<system_access_entry::SystemAccessEntrySpec>;
#[doc = "SYSTEM ACCESS"]
pub mod system_access_entry;
#[doc = "PIDR4 (rw) register accessor: CoreSight Periperal ID4\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pidr4`]
module"]
#[doc(alias = "PIDR4")]
pub type Pidr4 = crate::Reg<pidr4::Pidr4Spec>;
#[doc = "CoreSight Periperal ID4"]
pub mod pidr4;
#[doc = "PIDR5 (rw) register accessor: CoreSight Periperal ID5\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pidr5`]
module"]
#[doc(alias = "PIDR5")]
pub type Pidr5 = crate::Reg<pidr5::Pidr5Spec>;
#[doc = "CoreSight Periperal ID5"]
pub mod pidr5;
#[doc = "PIDR6 (rw) register accessor: CoreSight Periperal ID6\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pidr6`]
module"]
#[doc(alias = "PIDR6")]
pub type Pidr6 = crate::Reg<pidr6::Pidr6Spec>;
#[doc = "CoreSight Periperal ID6"]
pub mod pidr6;
#[doc = "PIDR7 (rw) register accessor: CoreSight Periperal ID7\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pidr7`]
module"]
#[doc(alias = "PIDR7")]
pub type Pidr7 = crate::Reg<pidr7::Pidr7Spec>;
#[doc = "CoreSight Periperal ID7"]
pub mod pidr7;
#[doc = "PIDR0 (rw) register accessor: CoreSight Periperal ID0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pidr0`]
module"]
#[doc(alias = "PIDR0")]
pub type Pidr0 = crate::Reg<pidr0::Pidr0Spec>;
#[doc = "CoreSight Periperal ID0"]
pub mod pidr0;
#[doc = "PIDR1 (rw) register accessor: CoreSight Periperal ID1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pidr1`]
module"]
#[doc(alias = "PIDR1")]
pub type Pidr1 = crate::Reg<pidr1::Pidr1Spec>;
#[doc = "CoreSight Periperal ID1"]
pub mod pidr1;
#[doc = "PIDR2 (rw) register accessor: CoreSight Periperal ID2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pidr2`]
module"]
#[doc(alias = "PIDR2")]
pub type Pidr2 = crate::Reg<pidr2::Pidr2Spec>;
#[doc = "CoreSight Periperal ID2"]
pub mod pidr2;
#[doc = "PIDR3 (rw) register accessor: CoreSight Periperal ID3\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pidr3`]
module"]
#[doc(alias = "PIDR3")]
pub type Pidr3 = crate::Reg<pidr3::Pidr3Spec>;
#[doc = "CoreSight Periperal ID3"]
pub mod pidr3;
#[doc = "CIDR0 (rw) register accessor: CoreSight Component ID0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cidr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cidr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cidr0`]
module"]
#[doc(alias = "CIDR0")]
pub type Cidr0 = crate::Reg<cidr0::Cidr0Spec>;
#[doc = "CoreSight Component ID0"]
pub mod cidr0;
#[doc = "CIDR1 (rw) register accessor: CoreSight Component ID1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cidr1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cidr1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cidr1`]
module"]
#[doc(alias = "CIDR1")]
pub type Cidr1 = crate::Reg<cidr1::Cidr1Spec>;
#[doc = "CoreSight Component ID1"]
pub mod cidr1;
#[doc = "CIDR2 (rw) register accessor: CoreSight Component ID2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cidr2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cidr2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cidr2`]
module"]
#[doc(alias = "CIDR2")]
pub type Cidr2 = crate::Reg<cidr2::Cidr2Spec>;
#[doc = "CoreSight Component ID2"]
pub mod cidr2;
#[doc = "CIDR3 (rw) register accessor: CoreSight Component ID3\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cidr3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cidr3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cidr3`]
module"]
#[doc(alias = "CIDR3")]
pub type Cidr3 = crate::Reg<cidr3::Cidr3Spec>;
#[doc = "CoreSight Component ID3"]
pub mod cidr3;
