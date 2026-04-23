#[doc = "Register `SAU_RBAR` reader"]
pub type R = crate::R<SauRbarSpec>;
#[doc = "Register `SAU_RBAR` writer"]
pub type W = crate::W<SauRbarSpec>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader;
#[doc = "Field `BADDR` reader - Holds bits \\[31:5\\]
of the base address for the selected SAU region"]
pub type BaddrR = crate::FieldReader<u32>;
#[doc = "Field `BADDR` writer - Holds bits \\[31:5\\]
of the base address for the selected SAU region"]
pub type BaddrW<'a, REG> = crate::FieldWriter<'a, REG, 27, u32>;
impl R {
    #[doc = "Bits 0:4 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:31 - Holds bits \\[31:5\\]
of the base address for the selected SAU region"]
    #[inline(always)]
    pub fn baddr(&self) -> BaddrR {
        BaddrR::new((self.bits >> 5) & 0x07ff_ffff)
    }
}
impl W {
    #[doc = "Bits 5:31 - Holds bits \\[31:5\\]
of the base address for the selected SAU region"]
    #[inline(always)]
    #[must_use]
    pub fn baddr(&mut self) -> BaddrW<SauRbarSpec> {
        BaddrW::new(self, 5)
    }
}
#[doc = "Provides indirect read and write access to the base address of the currently selected SAU region\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_rbar::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_rbar::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SauRbarSpec;
impl crate::RegisterSpec for SauRbarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sau_rbar::R`](R) reader structure"]
impl crate::Readable for SauRbarSpec {}
#[doc = "`write(|w| ..)` method takes [`sau_rbar::W`](W) writer structure"]
impl crate::Writable for SauRbarSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SAU_RBAR to value 0"]
impl crate::Resettable for SauRbarSpec {
    const RESET_VALUE: u32 = 0;
}
