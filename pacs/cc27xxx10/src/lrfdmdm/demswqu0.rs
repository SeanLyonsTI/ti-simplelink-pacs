#[doc = "Register `DEMSWQU0` reader"]
pub type R = crate::R<Demswqu0Spec>;
#[doc = "Register `DEMSWQU0` writer"]
pub type W = crate::W<Demswqu0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Reflen {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Reflen> for u8 {
    #[inline(always)]
    fn from(variant: Reflen) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Reflen {
    type Ux = u8;
}
impl crate::IsEnum for Reflen {}
#[doc = "Field `REFLEN` reader - Internal. Only to be used through TI provided API."]
pub type ReflenR = crate::FieldReader<Reflen>;
impl ReflenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Reflen> {
        match self.bits {
            31 => Some(Reflen::Allones),
            0 => Some(Reflen::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Reflen::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Reflen::Allzeros
    }
}
#[doc = "Field `REFLEN` writer - Internal. Only to be used through TI provided API."]
pub type ReflenW<'a, REG> = crate::FieldWriter<'a, REG, 5, Reflen>;
impl<'a, REG> ReflenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Reflen::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Reflen::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Run> for bool {
    #[inline(always)]
    fn from(variant: Run) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RUN` reader - Internal. Only to be used through TI provided API."]
pub type RunR = crate::BitReader<Run>;
impl RunR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Run {
        match self.bits {
            true => Run::On,
            false => Run::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Run::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Run::Off
    }
}
#[doc = "Field `RUN` writer - Internal. Only to be used through TI provided API."]
pub type RunW<'a, REG> = crate::BitWriter<'a, REG, Run>;
impl<'a, REG> RunW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Run::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Run::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Automafc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Automafc> for bool {
    #[inline(always)]
    fn from(variant: Automafc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUTOMAFC` reader - Internal. Only to be used through TI provided API."]
pub type AutomafcR = crate::BitReader<Automafc>;
impl AutomafcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Automafc {
        match self.bits {
            true => Automafc::On,
            false => Automafc::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Automafc::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Automafc::Off
    }
}
#[doc = "Field `AUTOMAFC` writer - Internal. Only to be used through TI provided API."]
pub type AutomafcW<'a, REG> = crate::BitWriter<'a, REG, Automafc>;
impl<'a, REG> AutomafcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Automafc::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Automafc::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syncmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Syncmode> for bool {
    #[inline(always)]
    fn from(variant: Syncmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYNCMODE` reader - Internal. Only to be used through TI provided API."]
pub type SyncmodeR = crate::BitReader<Syncmode>;
impl SyncmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Syncmode {
        match self.bits {
            true => Syncmode::One,
            false => Syncmode::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Syncmode::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Syncmode::Zero
    }
}
#[doc = "Field `SYNCMODE` writer - Internal. Only to be used through TI provided API."]
pub type SyncmodeW<'a, REG> = crate::BitWriter<'a, REG, Syncmode>;
impl<'a, REG> SyncmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Syncmode::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Syncmode::Zero)
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reflen(&self) -> ReflenR {
        ReflenR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn run(&self) -> RunR {
        RunR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn automafc(&self) -> AutomafcR {
        AutomafcR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn syncmode(&self) -> SyncmodeR {
        SyncmodeR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn reflen(&mut self) -> ReflenW<Demswqu0Spec> {
        ReflenW::new(self, 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn run(&mut self) -> RunW<Demswqu0Spec> {
        RunW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn automafc(&mut self) -> AutomafcW<Demswqu0Spec> {
        AutomafcW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn syncmode(&mut self) -> SyncmodeW<Demswqu0Spec> {
        SyncmodeW::new(self, 7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswqu0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswqu0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demswqu0Spec;
impl crate::RegisterSpec for Demswqu0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demswqu0::R`](R) reader structure"]
impl crate::Readable for Demswqu0Spec {}
#[doc = "`write(|w| ..)` method takes [`demswqu0::W`](W) writer structure"]
impl crate::Writable for Demswqu0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMSWQU0 to value 0"]
impl crate::Resettable for Demswqu0Spec {
    const RESET_VALUE: u32 = 0;
}
