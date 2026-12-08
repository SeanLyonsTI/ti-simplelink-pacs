#[doc = "Register `OUTPTR` reader"]
pub type R = crate::R<OutptrSpec>;
#[doc = "Register `OUTPTR` writer"]
pub type W = crate::W<OutptrSpec>;
#[doc = "Field `PTR` reader - Value of the DMA output buffer pointer currently used by the DMA controller Incremented by 1 (byte) or 2 (word) for each AHB access."]
pub type PtrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Value of the DMA output buffer pointer currently used by the DMA controller Incremented by 1 (byte) or 2 (word) for each AHB access."]
    #[inline(always)]
    pub fn ptr(&self) -> PtrR {
        PtrR::new(self.bits)
    }
}
impl W {}
#[doc = "This register configures DMA output buffer current pointer\n\nYou can [`read`](crate::Reg::read) this register and get [`outptr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`outptr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutptrSpec;
impl crate::RegisterSpec for OutptrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`outptr::R`](R) reader structure"]
impl crate::Readable for OutptrSpec {}
#[doc = "`write(|w| ..)` method takes [`outptr::W`](W) writer structure"]
impl crate::Writable for OutptrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OUTPTR to value 0"]
impl crate::Resettable for OutptrSpec {}
