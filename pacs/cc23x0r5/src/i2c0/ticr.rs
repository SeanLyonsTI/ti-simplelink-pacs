#[doc = "Register `TICR` reader"]
pub type R = crate::R<TicrSpec>;
#[doc = "Register `TICR` writer"]
pub type W = crate::W<TicrSpec>;
#[doc = "Data interrupt clear\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dataic {
    #[doc = "1: Clear interrupt Writing 1 to this bit clears TRIS.DATARIS and TMIS.DATAMIS"]
    En = 1,
    #[doc = "0: No effect"]
    Dis = 0,
}
impl From<Dataic> for bool {
    #[inline(always)]
    fn from(variant: Dataic) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DATAIC` writer - Data interrupt clear"]
pub type DataicW<'a, REG> = crate::BitWriter<'a, REG, Dataic>;
impl<'a, REG> DataicW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt Writing 1 to this bit clears TRIS.DATARIS and TMIS.DATAMIS"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dataic::En)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dataic::Dis)
    }
}
#[doc = "Start condition interrupt clear\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Startic {
    #[doc = "1: Clear interrupt Writing 1 to this bit clears TRIS.STARTRIS and TMIS.STARTMIS"]
    En = 1,
    #[doc = "0: No effect"]
    Dis = 0,
}
impl From<Startic> for bool {
    #[inline(always)]
    fn from(variant: Startic) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STARTIC` writer - Start condition interrupt clear"]
pub type StarticW<'a, REG> = crate::BitWriter<'a, REG, Startic>;
impl<'a, REG> StarticW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt Writing 1 to this bit clears TRIS.STARTRIS and TMIS.STARTMIS"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Startic::En)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Startic::Dis)
    }
}
#[doc = "Stop condition interrupt clear\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopic {
    #[doc = "1: Clear interrupt Writing 1 to this bit clears TRIS.STOPRIS and TMIS.STOPMIS"]
    En = 1,
    #[doc = "0: No effect"]
    Dis = 0,
}
impl From<Stopic> for bool {
    #[inline(always)]
    fn from(variant: Stopic) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STOPIC` reader - Stop condition interrupt clear"]
pub type StopicR = crate::BitReader<Stopic>;
impl StopicR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stopic {
        match self.bits {
            true => Stopic::En,
            false => Stopic::Dis,
        }
    }
    #[doc = "Clear interrupt Writing 1 to this bit clears TRIS.STOPRIS and TMIS.STOPMIS"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Stopic::En
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Stopic::Dis
    }
}
#[doc = "Field `STOPIC` writer - Stop condition interrupt clear"]
pub type StopicW<'a, REG> = crate::BitWriter<'a, REG, Stopic>;
impl<'a, REG> StopicW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt Writing 1 to this bit clears TRIS.STOPRIS and TMIS.STOPMIS"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Stopic::En)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Stopic::Dis)
    }
}
impl R {
    #[doc = "Bit 2 - Stop condition interrupt clear"]
    #[inline(always)]
    pub fn stopic(&self) -> StopicR {
        StopicR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data interrupt clear"]
    #[inline(always)]
    #[must_use]
    pub fn dataic(&mut self) -> DataicW<TicrSpec> {
        DataicW::new(self, 0)
    }
    #[doc = "Bit 1 - Start condition interrupt clear"]
    #[inline(always)]
    #[must_use]
    pub fn startic(&mut self) -> StarticW<TicrSpec> {
        StarticW::new(self, 1)
    }
    #[doc = "Bit 2 - Stop condition interrupt clear"]
    #[inline(always)]
    #[must_use]
    pub fn stopic(&mut self) -> StopicW<TicrSpec> {
        StopicW::new(self, 2)
    }
}
#[doc = "Target Interrupt Clear This register clears the raw interrupt TRIS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ticr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ticr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TicrSpec;
impl crate::RegisterSpec for TicrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ticr::R`](R) reader structure"]
impl crate::Readable for TicrSpec {}
#[doc = "`write(|w| ..)` method takes [`ticr::W`](W) writer structure"]
impl crate::Writable for TicrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TICR to value 0"]
impl crate::Resettable for TicrSpec {
    const RESET_VALUE: u32 = 0;
}
