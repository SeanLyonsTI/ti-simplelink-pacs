#[doc = "Register `LSECTL` reader"]
pub type R = crate::R<LsectlSpec>;
#[doc = "Register `LSECTL` writer"]
pub type W = crate::W<LsectlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Interleaved = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mirrored = 0,
}
impl From<Memory> for bool {
    #[inline(always)]
    fn from(variant: Memory) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMORY` reader - Internal. Only to be used through TI provided API."]
pub type MemoryR = crate::BitReader<Memory>;
impl MemoryR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memory {
        match self.bits {
            true => Memory::Interleaved,
            false => Memory::Mirrored,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_interleaved(&self) -> bool {
        *self == Memory::Interleaved
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mirrored(&self) -> bool {
        *self == Memory::Mirrored
    }
}
#[doc = "Field `MEMORY` writer - Internal. Only to be used through TI provided API."]
pub type MemoryW<'a, REG> = crate::BitWriter<'a, REG, Memory>;
impl<'a, REG> MemoryW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn interleaved(self) -> &'a mut crate::W<REG> {
        self.variant(Memory::Interleaved)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mirrored(self) -> &'a mut crate::W<REG> {
        self.variant(Memory::Mirrored)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheduling {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hpipeline = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Pipeline = 0,
}
impl From<Scheduling> for bool {
    #[inline(always)]
    fn from(variant: Scheduling) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SCHEDULING` reader - Internal. Only to be used through TI provided API."]
pub type SchedulingR = crate::BitReader<Scheduling>;
impl SchedulingR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Scheduling {
        match self.bits {
            true => Scheduling::Hpipeline,
            false => Scheduling::Pipeline,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hpipeline(&self) -> bool {
        *self == Scheduling::Hpipeline
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pipeline(&self) -> bool {
        *self == Scheduling::Pipeline
    }
}
#[doc = "Field `SCHEDULING` writer - Internal. Only to be used through TI provided API."]
pub type SchedulingW<'a, REG> = crate::BitWriter<'a, REG, Scheduling>;
impl<'a, REG> SchedulingW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hpipeline(self) -> &'a mut crate::W<REG> {
        self.variant(Scheduling::Hpipeline)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pipeline(self) -> &'a mut crate::W<REG> {
        self.variant(Scheduling::Pipeline)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bitrev {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bitrev> for bool {
    #[inline(always)]
    fn from(variant: Bitrev) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BITREV` reader - Internal. Only to be used through TI provided API."]
pub type BitrevR = crate::BitReader<Bitrev>;
impl BitrevR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bitrev {
        match self.bits {
            true => Bitrev::En,
            false => Bitrev::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bitrev::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bitrev::Dis
    }
}
#[doc = "Field `BITREV` writer - Internal. Only to be used through TI provided API."]
pub type BitrevW<'a, REG> = crate::BitWriter<'a, REG, Bitrev>;
impl<'a, REG> BitrevW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bitrev::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bitrev::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn memory(&self) -> MemoryR {
        MemoryR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn scheduling(&self) -> SchedulingR {
        SchedulingR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bitrev(&self) -> BitrevR {
        BitrevR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn memory(&mut self) -> MemoryW<LsectlSpec> {
        MemoryW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn scheduling(&mut self) -> SchedulingW<LsectlSpec> {
        SchedulingW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bitrev(&mut self) -> BitrevW<LsectlSpec> {
        BitrevW::new(self, 2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsectl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsectl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsectlSpec;
impl crate::RegisterSpec for LsectlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lsectl::R`](R) reader structure"]
impl crate::Readable for LsectlSpec {}
#[doc = "`write(|w| ..)` method takes [`lsectl::W`](W) writer structure"]
impl crate::Writable for LsectlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LSECTL to value 0"]
impl crate::Resettable for LsectlSpec {
    const RESET_VALUE: u32 = 0;
}
