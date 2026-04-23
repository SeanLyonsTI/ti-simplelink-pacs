#[doc = "Register `SAU_CTRL` reader"]
pub type R = crate::R<SauCtrlSpec>;
#[doc = "Register `SAU_CTRL` writer"]
pub type W = crate::W<SauCtrlSpec>;
#[doc = "Field `ENABLE` reader - Enables the SAU"]
pub type EnableR = crate::BitReader;
#[doc = "Field `ENABLE` writer - Enables the SAU"]
pub type EnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ALLNS` reader - When SAU_CTRL.ENABLE is 0 this bit controls if the memory is marked as Non-secure or Secure"]
pub type AllnsR = crate::BitReader;
#[doc = "Field `ALLNS` writer - When SAU_CTRL.ENABLE is 0 this bit controls if the memory is marked as Non-secure or Secure"]
pub type AllnsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bit 0 - Enables the SAU"]
    #[inline(always)]
    pub fn enable(&self) -> EnableR {
        EnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - When SAU_CTRL.ENABLE is 0 this bit controls if the memory is marked as Non-secure or Secure"]
    #[inline(always)]
    pub fn allns(&self) -> AllnsR {
        AllnsR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 2) & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Bit 0 - Enables the SAU"]
    #[inline(always)]
    #[must_use]
    pub fn enable(&mut self) -> EnableW<SauCtrlSpec> {
        EnableW::new(self, 0)
    }
    #[doc = "Bit 1 - When SAU_CTRL.ENABLE is 0 this bit controls if the memory is marked as Non-secure or Secure"]
    #[inline(always)]
    #[must_use]
    pub fn allns(&mut self) -> AllnsW<SauCtrlSpec> {
        AllnsW::new(self, 1)
    }
}
#[doc = "Allows enabling of the Security Attribution Unit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_ctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_ctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SauCtrlSpec;
impl crate::RegisterSpec for SauCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sau_ctrl::R`](R) reader structure"]
impl crate::Readable for SauCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`sau_ctrl::W`](W) writer structure"]
impl crate::Writable for SauCtrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SAU_CTRL to value 0"]
impl crate::Resettable for SauCtrlSpec {
    const RESET_VALUE: u32 = 0;
}
