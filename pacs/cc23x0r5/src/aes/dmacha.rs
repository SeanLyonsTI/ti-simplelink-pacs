#[doc = "Register `DMACHA` reader"]
pub type R = crate::R<DmachaSpec>;
#[doc = "Register `DMACHA` writer"]
pub type W = crate::W<DmachaSpec>;
#[doc = "Field `VAL` reader - Value transferred through DMA Channel A"]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Value transferred through DMA Channel A"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Value transferred through DMA Channel A"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Value transferred through DMA Channel A"]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, DmachaSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "DMA Channel A data transfer DMA accesses this register to read or write contents from sequential addresses specifed by DMA.ADRCHA.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmacha::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmacha::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmachaSpec;
impl crate::RegisterSpec for DmachaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmacha::R`](R) reader structure"]
impl crate::Readable for DmachaSpec {}
#[doc = "`write(|w| ..)` method takes [`dmacha::W`](W) writer structure"]
impl crate::Writable for DmachaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACHA to value 0"]
impl crate::Resettable for DmachaSpec {}
