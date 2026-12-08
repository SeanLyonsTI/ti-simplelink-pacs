#[doc = "Register `MEMTYPE` reader"]
pub type R = crate::R<MemtypeSpec>;
#[doc = "Register `MEMTYPE` writer"]
pub type W = crate::W<MemtypeSpec>;
#[doc = "Field `SYSMEM` reader - System memory present. Indicates whether system memory is present on the bus that connects to the ROM table. 0x0:System memory not present on bus. this is a dedicated debug bus. 0x1:System memory is present on bus."]
pub type SysmemR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - System memory present. Indicates whether system memory is present on the bus that connects to the ROM table. 0x0:System memory not present on bus. this is a dedicated debug bus. 0x1:System memory is present on bus."]
    #[inline(always)]
    pub fn sysmem(&self) -> SysmemR {
        SysmemR::new((self.bits & 1) != 0)
    }
}
impl W {}
#[doc = "MEMTYPE Register Identifies the type of memory present on the bus that connects the DAP to the ROM Table.\n\nYou can [`read`](crate::Reg::read) this register and get [`memtype::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`memtype::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MemtypeSpec;
impl crate::RegisterSpec for MemtypeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`memtype::R`](R) reader structure"]
impl crate::Readable for MemtypeSpec {}
#[doc = "`write(|w| ..)` method takes [`memtype::W`](W) writer structure"]
impl crate::Writable for MemtypeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MEMTYPE to value 0x01"]
impl crate::Resettable for MemtypeSpec {
    const RESET_VALUE: u32 = 0x01;
}
