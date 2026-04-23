#[doc = "Register `VGMTRIMDBG` reader"]
pub type R = crate::R<VgmtrimdbgSpec>;
#[doc = "Register `VGMTRIMDBG` writer"]
pub type W = crate::W<VgmtrimdbgSpec>;
#[doc = "Field `USHTDETTRIM` reader - These bits are used to trim VGM undershoot detector."]
pub type UshtdettrimR = crate::FieldReader;
#[doc = "Field `USHTDETTRIM` writer - These bits are used to trim VGM undershoot detector."]
pub type UshtdettrimW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `OSHDETTRIM` reader - These bits are used to trim VGM overshoot detector."]
pub type OshdettrimR = crate::FieldReader;
#[doc = "Field `OSHDETTRIM` writer - These bits are used to trim VGM overshoot detector."]
pub type OshdettrimW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `IBPROG` reader - These bits are used to program VGM bias current generator."]
pub type IbprogR = crate::FieldReader;
#[doc = "Field `IBPROG` writer - These bits are used to program VGM bias current generator."]
pub type IbprogW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `TMODE0` reader - Test mode bits for 3V SR latch reset."]
pub type Tmode0R = crate::FieldReader;
#[doc = "Field `TMODE0` writer - Test mode bits for 3V SR latch reset."]
pub type Tmode0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `TMODE1` reader - Test mode bits for low voltage SR latch reset."]
pub type Tmode1R = crate::FieldReader;
#[doc = "Field `TMODE1` writer - Test mode bits for low voltage SR latch reset."]
pub type Tmode1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `TMODE2` reader - Test mode for level shifter isolation."]
pub type Tmode2R = crate::FieldReader;
#[doc = "Field `TMODE2` writer - Test mode for level shifter isolation."]
pub type Tmode2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `TMODE3` reader - Test mode bits for VREF mux selection for undershoot detector."]
pub type Tmode3R = crate::FieldReader;
#[doc = "Field `TMODE3` writer - Test mode bits for VREF mux selection for undershoot detector."]
pub type Tmode3W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `TMODE4` reader - Test mode bits for VREF mux selection for overshoot detector."]
pub type Tmode4R = crate::FieldReader;
#[doc = "Field `TMODE4` writer - Test mode bits for VREF mux selection for overshoot detector."]
pub type Tmode4W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `TMODE5` reader - Test mode bit for glitchy supply mux selection."]
pub type Tmode5R = crate::BitReader;
#[doc = "Field `TMODE5` writer - Test mode bit for glitchy supply mux selection."]
pub type Tmode5W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - These bits are used to trim VGM undershoot detector."]
    #[inline(always)]
    pub fn ushtdettrim(&self) -> UshtdettrimR {
        UshtdettrimR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - These bits are used to trim VGM overshoot detector."]
    #[inline(always)]
    pub fn oshdettrim(&self) -> OshdettrimR {
        OshdettrimR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - These bits are used to program VGM bias current generator."]
    #[inline(always)]
    pub fn ibprog(&self) -> IbprogR {
        IbprogR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:17 - Test mode bits for 3V SR latch reset."]
    #[inline(always)]
    pub fn tmode0(&self) -> Tmode0R {
        Tmode0R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Test mode bits for low voltage SR latch reset."]
    #[inline(always)]
    pub fn tmode1(&self) -> Tmode1R {
        Tmode1R::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Test mode for level shifter isolation."]
    #[inline(always)]
    pub fn tmode2(&self) -> Tmode2R {
        Tmode2R::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:26 - Test mode bits for VREF mux selection for undershoot detector."]
    #[inline(always)]
    pub fn tmode3(&self) -> Tmode3R {
        Tmode3R::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 27:29 - Test mode bits for VREF mux selection for overshoot detector."]
    #[inline(always)]
    pub fn tmode4(&self) -> Tmode4R {
        Tmode4R::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bit 30 - Test mode bit for glitchy supply mux selection."]
    #[inline(always)]
    pub fn tmode5(&self) -> Tmode5R {
        Tmode5R::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - These bits are used to trim VGM undershoot detector."]
    #[inline(always)]
    #[must_use]
    pub fn ushtdettrim(&mut self) -> UshtdettrimW<VgmtrimdbgSpec> {
        UshtdettrimW::new(self, 0)
    }
    #[doc = "Bits 4:7 - These bits are used to trim VGM overshoot detector."]
    #[inline(always)]
    #[must_use]
    pub fn oshdettrim(&mut self) -> OshdettrimW<VgmtrimdbgSpec> {
        OshdettrimW::new(self, 4)
    }
    #[doc = "Bits 8:11 - These bits are used to program VGM bias current generator."]
    #[inline(always)]
    #[must_use]
    pub fn ibprog(&mut self) -> IbprogW<VgmtrimdbgSpec> {
        IbprogW::new(self, 8)
    }
    #[doc = "Bits 16:17 - Test mode bits for 3V SR latch reset."]
    #[inline(always)]
    #[must_use]
    pub fn tmode0(&mut self) -> Tmode0W<VgmtrimdbgSpec> {
        Tmode0W::new(self, 16)
    }
    #[doc = "Bits 18:19 - Test mode bits for low voltage SR latch reset."]
    #[inline(always)]
    #[must_use]
    pub fn tmode1(&mut self) -> Tmode1W<VgmtrimdbgSpec> {
        Tmode1W::new(self, 18)
    }
    #[doc = "Bits 20:21 - Test mode for level shifter isolation."]
    #[inline(always)]
    #[must_use]
    pub fn tmode2(&mut self) -> Tmode2W<VgmtrimdbgSpec> {
        Tmode2W::new(self, 20)
    }
    #[doc = "Bits 24:26 - Test mode bits for VREF mux selection for undershoot detector."]
    #[inline(always)]
    #[must_use]
    pub fn tmode3(&mut self) -> Tmode3W<VgmtrimdbgSpec> {
        Tmode3W::new(self, 24)
    }
    #[doc = "Bits 27:29 - Test mode bits for VREF mux selection for overshoot detector."]
    #[inline(always)]
    #[must_use]
    pub fn tmode4(&mut self) -> Tmode4W<VgmtrimdbgSpec> {
        Tmode4W::new(self, 27)
    }
    #[doc = "Bit 30 - Test mode bit for glitchy supply mux selection."]
    #[inline(always)]
    #[must_use]
    pub fn tmode5(&mut self) -> Tmode5W<VgmtrimdbgSpec> {
        Tmode5W::new(self, 30)
    }
}
#[doc = "This register is used to trim and debug VGM module.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vgmtrimdbg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vgmtrimdbg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VgmtrimdbgSpec;
impl crate::RegisterSpec for VgmtrimdbgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vgmtrimdbg::R`](R) reader structure"]
impl crate::Readable for VgmtrimdbgSpec {}
#[doc = "`write(|w| ..)` method takes [`vgmtrimdbg::W`](W) writer structure"]
impl crate::Writable for VgmtrimdbgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets VGMTRIMDBG to value 0"]
impl crate::Resettable for VgmtrimdbgSpec {
    const RESET_VALUE: u32 = 0;
}
