#[doc = "Register `CCR` reader"]
pub type R = crate::R<CcrSpec>;
#[doc = "Register `CCR` writer"]
pub type W = crate::W<CcrSpec>;
#[doc = "I2C loopback\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lpbk {
    #[doc = "1: Test mode (Loopback operation) enabled"]
    En = 1,
    #[doc = "0: Test mode (Loopback operation) disabled"]
    Dis = 0,
}
impl From<Lpbk> for bool {
    #[inline(always)]
    fn from(variant: Lpbk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LPBK` reader - I2C loopback"]
pub type LpbkR = crate::BitReader<Lpbk>;
impl LpbkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lpbk {
        match self.bits {
            true => Lpbk::En,
            false => Lpbk::Dis,
        }
    }
    #[doc = "Test mode (Loopback operation) enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lpbk::En
    }
    #[doc = "Test mode (Loopback operation) disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lpbk::Dis
    }
}
#[doc = "Field `LPBK` writer - I2C loopback"]
pub type LpbkW<'a, REG> = crate::BitWriter<'a, REG, Lpbk>;
impl<'a, REG> LpbkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Test mode (Loopback operation) enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lpbk::En)
    }
    #[doc = "Test mode (Loopback operation) disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lpbk::Dis)
    }
}
#[doc = "I2C controller function enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cfe {
    #[doc = "1: Controller mode enabled"]
    En = 1,
    #[doc = "0: Controller mode disabled"]
    Dis = 0,
}
impl From<Cfe> for bool {
    #[inline(always)]
    fn from(variant: Cfe) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CFE` reader - I2C controller function enable"]
pub type CfeR = crate::BitReader<Cfe>;
impl CfeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cfe {
        match self.bits {
            true => Cfe::En,
            false => Cfe::Dis,
        }
    }
    #[doc = "Controller mode enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cfe::En
    }
    #[doc = "Controller mode disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cfe::Dis
    }
}
#[doc = "Field `CFE` writer - I2C controller function enable"]
pub type CfeW<'a, REG> = crate::BitWriter<'a, REG, Cfe>;
impl<'a, REG> CfeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Controller mode enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cfe::En)
    }
    #[doc = "Controller mode disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cfe::Dis)
    }
}
#[doc = "I2C target function enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tfe {
    #[doc = "1: Target mode enabled"]
    En = 1,
    #[doc = "0: Target mode disabled"]
    Dis = 0,
}
impl From<Tfe> for bool {
    #[inline(always)]
    fn from(variant: Tfe) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TFE` reader - I2C target function enable"]
pub type TfeR = crate::BitReader<Tfe>;
impl TfeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tfe {
        match self.bits {
            true => Tfe::En,
            false => Tfe::Dis,
        }
    }
    #[doc = "Target mode enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Tfe::En
    }
    #[doc = "Target mode disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Tfe::Dis
    }
}
#[doc = "Field `TFE` writer - I2C target function enable"]
pub type TfeW<'a, REG> = crate::BitWriter<'a, REG, Tfe>;
impl<'a, REG> TfeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Target mode enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Tfe::En)
    }
    #[doc = "Target mode disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Tfe::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - I2C loopback"]
    #[inline(always)]
    pub fn lpbk(&self) -> LpbkR {
        LpbkR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - I2C controller function enable"]
    #[inline(always)]
    pub fn cfe(&self) -> CfeR {
        CfeR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - I2C target function enable"]
    #[inline(always)]
    pub fn tfe(&self) -> TfeR {
        TfeR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - I2C loopback"]
    #[inline(always)]
    #[must_use]
    pub fn lpbk(&mut self) -> LpbkW<CcrSpec> {
        LpbkW::new(self, 0)
    }
    #[doc = "Bit 4 - I2C controller function enable"]
    #[inline(always)]
    #[must_use]
    pub fn cfe(&mut self) -> CfeW<CcrSpec> {
        CfeW::new(self, 4)
    }
    #[doc = "Bit 5 - I2C target function enable"]
    #[inline(always)]
    #[must_use]
    pub fn tfe(&mut self) -> TfeW<CcrSpec> {
        TfeW::new(self, 5)
    }
}
#[doc = "Controller Configuration This register configures the mode (Controller or Target) and sets the interface for test mode loopback.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ccr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ccr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CcrSpec;
impl crate::RegisterSpec for CcrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccr::R`](R) reader structure"]
impl crate::Readable for CcrSpec {}
#[doc = "`write(|w| ..)` method takes [`ccr::W`](W) writer structure"]
impl crate::Writable for CcrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CCR to value 0"]
impl crate::Resettable for CcrSpec {
    const RESET_VALUE: u32 = 0;
}
