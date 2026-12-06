#[doc = "Register `TIMR` reader"]
pub type R = crate::R<TimrSpec>;
#[doc = "Register `TIMR` writer"]
pub type W = crate::W<TimrSpec>;
#[doc = "Data interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dataim {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Dataim> for bool {
    #[inline(always)]
    fn from(variant: Dataim) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DATAIM` reader - Data interrupt mask"]
pub type DataimR = crate::BitReader<Dataim>;
impl DataimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dataim {
        match self.bits {
            true => Dataim::En,
            false => Dataim::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dataim::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dataim::Dis
    }
}
#[doc = "Field `DATAIM` writer - Data interrupt mask"]
pub type DataimW<'a, REG> = crate::BitWriter<'a, REG, Dataim>;
impl<'a, REG> DataimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dataim::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dataim::Dis)
    }
}
#[doc = "Start condition interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Startim {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Startim> for bool {
    #[inline(always)]
    fn from(variant: Startim) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STARTIM` reader - Start condition interrupt mask"]
pub type StartimR = crate::BitReader<Startim>;
impl StartimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Startim {
        match self.bits {
            true => Startim::En,
            false => Startim::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Startim::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Startim::Dis
    }
}
#[doc = "Field `STARTIM` writer - Start condition interrupt mask"]
pub type StartimW<'a, REG> = crate::BitWriter<'a, REG, Startim>;
impl<'a, REG> StartimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Startim::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Startim::Dis)
    }
}
#[doc = "Stop condition interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopim {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Stopim> for bool {
    #[inline(always)]
    fn from(variant: Stopim) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STOPIM` reader - Stop condition interrupt mask"]
pub type StopimR = crate::BitReader<Stopim>;
impl StopimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stopim {
        match self.bits {
            true => Stopim::En,
            false => Stopim::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Stopim::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Stopim::Dis
    }
}
#[doc = "Field `STOPIM` writer - Stop condition interrupt mask"]
pub type StopimW<'a, REG> = crate::BitWriter<'a, REG, Stopim>;
impl<'a, REG> StopimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Stopim::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Stopim::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Data interrupt mask"]
    #[inline(always)]
    pub fn dataim(&self) -> DataimR {
        DataimR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Start condition interrupt mask"]
    #[inline(always)]
    pub fn startim(&self) -> StartimR {
        StartimR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Stop condition interrupt mask"]
    #[inline(always)]
    pub fn stopim(&self) -> StopimR {
        StopimR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data interrupt mask"]
    #[inline(always)]
    pub fn dataim(&mut self) -> DataimW<'_, TimrSpec> {
        DataimW::new(self, 0)
    }
    #[doc = "Bit 1 - Start condition interrupt mask"]
    #[inline(always)]
    pub fn startim(&mut self) -> StartimW<'_, TimrSpec> {
        StartimW::new(self, 1)
    }
    #[doc = "Bit 2 - Stop condition interrupt mask"]
    #[inline(always)]
    pub fn stopim(&mut self) -> StopimW<'_, TimrSpec> {
        StopimW::new(self, 2)
    }
}
#[doc = "Target interrupt mask This register controls whether a raw interrupt is promoted to a controller interrupt\n\nYou can [`read`](crate::Reg::read) this register and get [`timr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimrSpec;
impl crate::RegisterSpec for TimrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timr::R`](R) reader structure"]
impl crate::Readable for TimrSpec {}
#[doc = "`write(|w| ..)` method takes [`timr::W`](W) writer structure"]
impl crate::Writable for TimrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMR to value 0"]
impl crate::Resettable for TimrSpec {}
