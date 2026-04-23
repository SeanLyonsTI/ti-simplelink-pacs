#[doc = "Register `PARTID` reader"]
pub type R = crate::R<PartidSpec>;
#[doc = "Register `PARTID` writer"]
pub type W = crate::W<PartidSpec>;
#[doc = "Field `PART` reader - Bit pattern uniquely identifying a part"]
pub type PartR = crate::FieldReader<u16>;
#[doc = "Field `PART` writer - Bit pattern uniquely identifying a part"]
pub type PartW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `VARIANT` reader - Bit pattern uniquely identifying a variant of a part"]
pub type VariantR = crate::FieldReader;
#[doc = "Field `VARIANT` writer - Bit pattern uniquely identifying a variant of a part"]
pub type VariantW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `MINORREV` reader - Monotonic increasing value indicating a new revision of the SKU that preserves compatibility with lesser MINORREV values"]
pub type MinorrevR = crate::FieldReader;
#[doc = "Field `MINORREV` writer - Monotonic increasing value indicating a new revision of the SKU that preserves compatibility with lesser MINORREV values"]
pub type MinorrevW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `MAJORREV` reader - Monotonic increasing value indicating a new revision of the SKU significant enough that users of the device may have to revise PCB or software design"]
pub type MajorrevR = crate::FieldReader;
#[doc = "Field `MAJORREV` writer - Monotonic increasing value indicating a new revision of the SKU significant enough that users of the device may have to revise PCB or software design"]
pub type MajorrevW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Start bit\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    #[doc = "1: Set"]
    Set = 1,
    #[doc = "0: Clear"]
    Clr = 0,
}
impl From<Start> for bool {
    #[inline(always)]
    fn from(variant: Start) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `START` reader - Start bit"]
pub type StartR = crate::BitReader<Start>;
impl StartR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Start {
        match self.bits {
            true => Start::Set,
            false => Start::Clr,
        }
    }
    #[doc = "Set"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Start::Set
    }
    #[doc = "Clear"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Start::Clr
    }
}
#[doc = "Field `START` writer - Start bit"]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG, Start>;
impl<'a, REG> StartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Start::Set)
    }
    #[doc = "Clear"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Start::Clr)
    }
}
impl R {
    #[doc = "Bits 0:15 - Bit pattern uniquely identifying a part"]
    #[inline(always)]
    pub fn part(&self) -> PartR {
        PartR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Bit pattern uniquely identifying a variant of a part"]
    #[inline(always)]
    pub fn variant(&self) -> VariantR {
        VariantR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:27 - Monotonic increasing value indicating a new revision of the SKU that preserves compatibility with lesser MINORREV values"]
    #[inline(always)]
    pub fn minorrev(&self) -> MinorrevR {
        MinorrevR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:30 - Monotonic increasing value indicating a new revision of the SKU significant enough that users of the device may have to revise PCB or software design"]
    #[inline(always)]
    pub fn majorrev(&self) -> MajorrevR {
        MajorrevR::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - Start bit"]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:15 - Bit pattern uniquely identifying a part"]
    #[inline(always)]
    #[must_use]
    pub fn part(&mut self) -> PartW<PartidSpec> {
        PartW::new(self, 0)
    }
    #[doc = "Bits 16:23 - Bit pattern uniquely identifying a variant of a part"]
    #[inline(always)]
    #[must_use]
    pub fn variant(&mut self) -> VariantW<PartidSpec> {
        VariantW::new(self, 16)
    }
    #[doc = "Bits 24:27 - Monotonic increasing value indicating a new revision of the SKU that preserves compatibility with lesser MINORREV values"]
    #[inline(always)]
    #[must_use]
    pub fn minorrev(&mut self) -> MinorrevW<PartidSpec> {
        MinorrevW::new(self, 24)
    }
    #[doc = "Bits 28:30 - Monotonic increasing value indicating a new revision of the SKU significant enough that users of the device may have to revise PCB or software design"]
    #[inline(always)]
    #[must_use]
    pub fn majorrev(&mut self) -> MajorrevW<PartidSpec> {
        MajorrevW::new(self, 28)
    }
    #[doc = "Bit 31 - Start bit"]
    #[inline(always)]
    #[must_use]
    pub fn start(&mut self) -> StartW<PartidSpec> {
        StartW::new(self, 31)
    }
}
#[doc = "Part ID This register is programmed by boot code with Part ID information. Note: This 32-bit register value is provided as output to DEBUGSS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`partid::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`partid::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PartidSpec;
impl crate::RegisterSpec for PartidSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`partid::R`](R) reader structure"]
impl crate::Readable for PartidSpec {}
#[doc = "`write(|w| ..)` method takes [`partid::W`](W) writer structure"]
impl crate::Writable for PartidSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PARTID to value 0"]
impl crate::Resettable for PartidSpec {
    const RESET_VALUE: u32 = 0;
}
