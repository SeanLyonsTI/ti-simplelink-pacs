#[doc = "Register `BIST` reader"]
pub type R = crate::R<BistSpec>;
#[doc = "Register `BIST` writer"]
pub type W = crate::W<BistSpec>;
#[doc = "Field `RSTRT` reader - CRNG BIST Restart. When 1, starts BIST sequence. Ignored when BIST.RDY = 0"]
pub type RstrtR = crate::BitReader;
#[doc = "Field `RSTRT` writer - CRNG BIST Restart. When 1, starts BIST sequence. Ignored when BIST.RDY = 0"]
pub type RstrtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ERR` reader - CRNG BIST Error. When 1, BIST failed"]
pub type ErrR = crate::BitReader;
#[doc = "Field `CMPLT` reader - CRNG BIST Complete. When 1, BIST checks are done"]
pub type CmpltR = crate::BitReader;
#[doc = "Field `RDY` reader - CRNG BIST ready. When 1, BIST and health checks are complete"]
pub type RdyR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - CRNG BIST Restart. When 1, starts BIST sequence. Ignored when BIST.RDY = 0"]
    #[inline(always)]
    pub fn rstrt(&self) -> RstrtR {
        RstrtR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 16 - CRNG BIST Error. When 1, BIST failed"]
    #[inline(always)]
    pub fn err(&self) -> ErrR {
        ErrR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - CRNG BIST Complete. When 1, BIST checks are done"]
    #[inline(always)]
    pub fn cmplt(&self) -> CmpltR {
        CmpltR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - CRNG BIST ready. When 1, BIST and health checks are complete"]
    #[inline(always)]
    pub fn rdy(&self) -> RdyR {
        RdyR::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - CRNG BIST Restart. When 1, starts BIST sequence. Ignored when BIST.RDY = 0"]
    #[inline(always)]
    pub fn rstrt(&mut self) -> RstrtW<'_, BistSpec> {
        RstrtW::new(self, 0)
    }
}
#[doc = "BIST Controls and Status for CRNG\n\nYou can [`read`](crate::Reg::read) this register and get [`bist::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bist::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BistSpec;
impl crate::RegisterSpec for BistSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bist::R`](R) reader structure"]
impl crate::Readable for BistSpec {}
#[doc = "`write(|w| ..)` method takes [`bist::W`](W) writer structure"]
impl crate::Writable for BistSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BIST to value 0"]
impl crate::Resettable for BistSpec {}
