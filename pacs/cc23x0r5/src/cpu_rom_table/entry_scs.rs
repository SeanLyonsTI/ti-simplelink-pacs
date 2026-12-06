#[doc = "Register `EntrySCS` reader"]
pub type R = crate::R<EntryScsSpec>;
#[doc = "Register `EntrySCS` writer"]
pub type W = crate::W<EntryScsSpec>;
#[doc = "Field `EntryPresent` reader - This bit indicates whether an entry is present at this location in the ROM table. 0x0:Rom table entry is not present and must be skipped. 0x1:Rom table entry is present."]
pub type EntryPresentR = crate::BitReader;
#[doc = "Field `Format` reader - Base address of the highest 4KB block for the component, relative to the ROM address."]
pub type FormatR = crate::BitReader;
#[doc = "Field `AddressOffset` reader - Base address of the highest 4KB block for the component, relative to the ROM address."]
pub type AddressOffsetR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bit 0 - This bit indicates whether an entry is present at this location in the ROM table. 0x0:Rom table entry is not present and must be skipped. 0x1:Rom table entry is present."]
    #[inline(always)]
    pub fn entry_present(&self) -> EntryPresentR {
        EntryPresentR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Base address of the highest 4KB block for the component, relative to the ROM address."]
    #[inline(always)]
    pub fn format(&self) -> FormatR {
        FormatR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 12:31 - Base address of the highest 4KB block for the component, relative to the ROM address."]
    #[inline(always)]
    pub fn address_offset(&self) -> AddressOffsetR {
        AddressOffsetR::new((self.bits >> 12) & 0x000f_ffff)
    }
}
impl W {}
#[doc = "ROM Table Entry Points to the System Control Space (SCS) at 0xE000E000. This includes core debug control registers.\n\nYou can [`read`](crate::Reg::read) this register and get [`entry_scs::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`entry_scs::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EntryScsSpec;
impl crate::RegisterSpec for EntryScsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`entry_scs::R`](R) reader structure"]
impl crate::Readable for EntryScsSpec {}
#[doc = "`write(|w| ..)` method takes [`entry_scs::W`](W) writer structure"]
impl crate::Writable for EntryScsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EntrySCS to value 0xfff0_f003"]
impl crate::Resettable for EntryScsSpec {
    const RESET_VALUE: u32 = 0xfff0_f003;
}
