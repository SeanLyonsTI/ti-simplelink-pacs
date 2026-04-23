#[doc = "Register `MDMFCFG_MDMFRDCTL` reader"]
pub type R = crate::R<MdmfcfgMdmfrdctlSpec>;
#[doc = "Register `MDMFCFG_MDMFRDCTL` writer"]
pub type W = crate::W<MdmfcfgMdmfrdctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Wordszrd {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Bits16 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    Bits15 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    Bits14 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    Bits13 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    Bits12 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Bits11 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Bits10 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Bits9 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Bits8 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Bits7 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Bits6 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Bits5 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Bits4 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bits3 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Bits2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bits1 = 0,
}
impl From<Wordszrd> for u8 {
    #[inline(always)]
    fn from(variant: Wordszrd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Wordszrd {
    type Ux = u8;
}
impl crate::IsEnum for Wordszrd {}
#[doc = "Field `WORDSZRD` reader - Internal. Only to be used through TI provided API."]
pub type WordszrdR = crate::FieldReader<Wordszrd>;
impl WordszrdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wordszrd {
        match self.bits {
            15 => Wordszrd::Bits16,
            14 => Wordszrd::Bits15,
            13 => Wordszrd::Bits14,
            12 => Wordszrd::Bits13,
            11 => Wordszrd::Bits12,
            10 => Wordszrd::Bits11,
            9 => Wordszrd::Bits10,
            8 => Wordszrd::Bits9,
            7 => Wordszrd::Bits8,
            6 => Wordszrd::Bits7,
            5 => Wordszrd::Bits6,
            4 => Wordszrd::Bits5,
            3 => Wordszrd::Bits4,
            2 => Wordszrd::Bits3,
            1 => Wordszrd::Bits2,
            0 => Wordszrd::Bits1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == Wordszrd::Bits16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits15(&self) -> bool {
        *self == Wordszrd::Bits15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits14(&self) -> bool {
        *self == Wordszrd::Bits14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits13(&self) -> bool {
        *self == Wordszrd::Bits13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits12(&self) -> bool {
        *self == Wordszrd::Bits12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits11(&self) -> bool {
        *self == Wordszrd::Bits11
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits10(&self) -> bool {
        *self == Wordszrd::Bits10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits9(&self) -> bool {
        *self == Wordszrd::Bits9
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == Wordszrd::Bits8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits7(&self) -> bool {
        *self == Wordszrd::Bits7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits6(&self) -> bool {
        *self == Wordszrd::Bits6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits5(&self) -> bool {
        *self == Wordszrd::Bits5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits4(&self) -> bool {
        *self == Wordszrd::Bits4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits3(&self) -> bool {
        *self == Wordszrd::Bits3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits2(&self) -> bool {
        *self == Wordszrd::Bits2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits1(&self) -> bool {
        *self == Wordszrd::Bits1
    }
}
#[doc = "Field `WORDSZRD` writer - Internal. Only to be used through TI provided API."]
pub type WordszrdW<'a, REG> = crate::FieldWriter<'a, REG, 4, Wordszrd, crate::Safe>;
impl<'a, REG> WordszrdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits15(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits14(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits13(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits12(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits11(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits11)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits10(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits10)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits9(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits9)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits7(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits6(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits5(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits4(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits3(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits2(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits1(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszrd::Bits1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Aemptythr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Aemptythr> for u8 {
    #[inline(always)]
    fn from(variant: Aemptythr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Aemptythr {
    type Ux = u8;
}
impl crate::IsEnum for Aemptythr {}
#[doc = "Field `AEMPTYTHR` reader - Internal. Only to be used through TI provided API."]
pub type AemptythrR = crate::FieldReader<Aemptythr>;
impl AemptythrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Aemptythr> {
        match self.bits {
            255 => Some(Aemptythr::Allones),
            0 => Some(Aemptythr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Aemptythr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Aemptythr::Allzeros
    }
}
#[doc = "Field `AEMPTYTHR` writer - Internal. Only to be used through TI provided API."]
pub type AemptythrW<'a, REG> = crate::FieldWriter<'a, REG, 8, Aemptythr>;
impl<'a, REG> AemptythrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Aemptythr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Aemptythr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Afullthr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Afullthr> for u8 {
    #[inline(always)]
    fn from(variant: Afullthr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Afullthr {
    type Ux = u8;
}
impl crate::IsEnum for Afullthr {}
#[doc = "Field `AFULLTHR` reader - Internal. Only to be used through TI provided API."]
pub type AfullthrR = crate::FieldReader<Afullthr>;
impl AfullthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Afullthr> {
        match self.bits {
            255 => Some(Afullthr::Allones),
            0 => Some(Afullthr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Afullthr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Afullthr::Allzeros
    }
}
#[doc = "Field `AFULLTHR` writer - Internal. Only to be used through TI provided API."]
pub type AfullthrW<'a, REG> = crate::FieldWriter<'a, REG, 8, Afullthr>;
impl<'a, REG> AfullthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Afullthr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Afullthr::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn wordszrd(&self) -> WordszrdR {
        WordszrdR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn aemptythr(&self) -> AemptythrR {
        AemptythrR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn afullthr(&self) -> AfullthrR {
        AfullthrR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn wordszrd(&mut self) -> WordszrdW<MdmfcfgMdmfrdctlSpec> {
        WordszrdW::new(self, 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn aemptythr(&mut self) -> AemptythrW<MdmfcfgMdmfrdctlSpec> {
        AemptythrW::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn afullthr(&mut self) -> AfullthrW<MdmfcfgMdmfrdctlSpec> {
        AfullthrW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfcfg_mdmfrdctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfcfg_mdmfrdctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmfcfgMdmfrdctlSpec;
impl crate::RegisterSpec for MdmfcfgMdmfrdctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmfcfg_mdmfrdctl::R`](R) reader structure"]
impl crate::Readable for MdmfcfgMdmfrdctlSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmfcfg_mdmfrdctl::W`](W) writer structure"]
impl crate::Writable for MdmfcfgMdmfrdctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMFCFG_MDMFRDCTL to value 0"]
impl crate::Resettable for MdmfcfgMdmfrdctlSpec {
    const RESET_VALUE: u32 = 0;
}
