#[doc = "Register `TDCPRECNTR` reader"]
pub type R = crate::R<TdcprecntrSpec>;
#[doc = "Register `TDCPRECNTR` writer"]
pub type W = crate::W<TdcprecntrSpec>;
#[doc = "Field `CNT` reader - Internal. Only to be used through TI provided API."]
pub type CntR = crate::FieldReader<u16>;
#[doc = "Field `CAPT` reader - Internal. Only to be used through TI provided API."]
pub type CaptR = crate::BitReader;
#[doc = "Field `CAPT` writer - Internal. Only to be used through TI provided API."]
pub type CaptW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn capt(&self) -> CaptR {
        CaptR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn capt(&mut self) -> CaptW<'_, TdcprecntrSpec> {
        CaptW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`tdcprecntr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tdcprecntr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcprecntrSpec;
impl crate::RegisterSpec for TdcprecntrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcprecntr::R`](R) reader structure"]
impl crate::Readable for TdcprecntrSpec {}
#[doc = "`write(|w| ..)` method takes [`tdcprecntr::W`](W) writer structure"]
impl crate::Writable for TdcprecntrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TDCPRECNTR to value 0"]
impl crate::Resettable for TdcprecntrSpec {}
