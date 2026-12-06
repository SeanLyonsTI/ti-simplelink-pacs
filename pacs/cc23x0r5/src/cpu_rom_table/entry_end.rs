#[doc = "Register `EntryEnd` reader"]
pub type R = crate::R<EntryEndSpec>;
#[doc = "Register `EntryEnd` writer"]
pub type W = crate::W<EntryEndSpec>;
#[doc = "Field `END` reader - Blank ROM Table entry indicating the end of the ROM Table content."]
pub type EndR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Blank ROM Table entry indicating the end of the ROM Table content."]
    #[inline(always)]
    pub fn end(&self) -> EndR {
        EndR::new(self.bits)
    }
}
impl W {}
#[doc = "ROM Table Entry Marks of end of table.\n\nYou can [`read`](crate::Reg::read) this register and get [`entry_end::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`entry_end::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EntryEndSpec;
impl crate::RegisterSpec for EntryEndSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`entry_end::R`](R) reader structure"]
impl crate::Readable for EntryEndSpec {}
#[doc = "`write(|w| ..)` method takes [`entry_end::W`](W) writer structure"]
impl crate::Writable for EntryEndSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EntryEnd to value 0"]
impl crate::Resettable for EntryEndSpec {}
