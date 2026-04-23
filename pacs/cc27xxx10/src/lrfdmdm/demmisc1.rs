#[doc = "Register `DEMMISC1` reader"]
pub type R = crate::R<Demmisc1Spec>;
#[doc = "Register `DEMMISC1` writer"]
pub type W = crate::W<Demmisc1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Chfibw {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Bw0_29 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bw0_41667 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Bw0_3333 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bw0_5 = 0,
}
impl From<Chfibw> for u8 {
    #[inline(always)]
    fn from(variant: Chfibw) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Chfibw {
    type Ux = u8;
}
impl crate::IsEnum for Chfibw {}
#[doc = "Field `CHFIBW` reader - Internal. Only to be used through TI provided API."]
pub type ChfibwR = crate::FieldReader<Chfibw>;
impl ChfibwR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Chfibw {
        match self.bits {
            3 => Chfibw::Bw0_29,
            2 => Chfibw::Bw0_41667,
            1 => Chfibw::Bw0_3333,
            0 => Chfibw::Bw0_5,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bw0_29(&self) -> bool {
        *self == Chfibw::Bw0_29
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bw0_41667(&self) -> bool {
        *self == Chfibw::Bw0_41667
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bw0_3333(&self) -> bool {
        *self == Chfibw::Bw0_3333
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bw0_5(&self) -> bool {
        *self == Chfibw::Bw0_5
    }
}
#[doc = "Field `CHFIBW` writer - Internal. Only to be used through TI provided API."]
pub type ChfibwW<'a, REG> = crate::FieldWriter<'a, REG, 2, Chfibw, crate::Safe>;
impl<'a, REG> ChfibwW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bw0_29(self) -> &'a mut crate::W<REG> {
        self.variant(Chfibw::Bw0_29)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bw0_41667(self) -> &'a mut crate::W<REG> {
        self.variant(Chfibw::Bw0_41667)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bw0_3333(self) -> &'a mut crate::W<REG> {
        self.variant(Chfibw::Bw0_3333)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bw0_5(self) -> &'a mut crate::W<REG> {
        self.variant(Chfibw::Bw0_5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mge1srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Chfi = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Fexb1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Fidc = 0,
}
impl From<Mge1srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Mge1srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mge1srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Mge1srcsel {}
#[doc = "Field `MGE1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Mge1srcselR = crate::FieldReader<Mge1srcsel>;
impl Mge1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mge1srcsel> {
        match self.bits {
            2 => Some(Mge1srcsel::Chfi),
            1 => Some(Mge1srcsel::Fexb1),
            0 => Some(Mge1srcsel::Fidc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_chfi(&self) -> bool {
        *self == Mge1srcsel::Chfi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fexb1(&self) -> bool {
        *self == Mge1srcsel::Fexb1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fidc(&self) -> bool {
        *self == Mge1srcsel::Fidc
    }
}
#[doc = "Field `MGE1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Mge1srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Mge1srcsel>;
impl<'a, REG> Mge1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn chfi(self) -> &'a mut crate::W<REG> {
        self.variant(Mge1srcsel::Chfi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fexb1(self) -> &'a mut crate::W<REG> {
        self.variant(Mge1srcsel::Fexb1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fidc(self) -> &'a mut crate::W<REG> {
        self.variant(Mge1srcsel::Fidc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cdccolrst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Cdccolrst> for bool {
    #[inline(always)]
    fn from(variant: Cdccolrst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CDCCOLRST` reader - Internal. Only to be used through TI provided API."]
pub type CdccolrstR = crate::BitReader<Cdccolrst>;
impl CdccolrstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cdccolrst {
        match self.bits {
            true => Cdccolrst::En,
            false => Cdccolrst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cdccolrst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cdccolrst::Dis
    }
}
#[doc = "Field `CDCCOLRST` writer - Internal. Only to be used through TI provided API."]
pub type CdccolrstW<'a, REG> = crate::BitWriter<'a, REG, Cdccolrst>;
impl<'a, REG> CdccolrstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cdccolrst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cdccolrst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cdctgainex {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cdctgainex> for u8 {
    #[inline(always)]
    fn from(variant: Cdctgainex) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cdctgainex {
    type Ux = u8;
}
impl crate::IsEnum for Cdctgainex {}
#[doc = "Field `CDCTGAINEX` reader - Internal. Only to be used through TI provided API."]
pub type CdctgainexR = crate::FieldReader<Cdctgainex>;
impl CdctgainexR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cdctgainex> {
        match self.bits {
            7 => Some(Cdctgainex::Allones),
            0 => Some(Cdctgainex::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cdctgainex::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cdctgainex::Allzeros
    }
}
#[doc = "Field `CDCTGAINEX` writer - Internal. Only to be used through TI provided API."]
pub type CdctgainexW<'a, REG> = crate::FieldWriter<'a, REG, 3, Cdctgainex>;
impl<'a, REG> CdctgainexW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cdctgainex::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cdctgainex::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cdctgainma {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cdctgainma> for u8 {
    #[inline(always)]
    fn from(variant: Cdctgainma) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cdctgainma {
    type Ux = u8;
}
impl crate::IsEnum for Cdctgainma {}
#[doc = "Field `CDCTGAINMA` reader - Internal. Only to be used through TI provided API."]
pub type CdctgainmaR = crate::FieldReader<Cdctgainma>;
impl CdctgainmaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cdctgainma> {
        match self.bits {
            31 => Some(Cdctgainma::Allones),
            0 => Some(Cdctgainma::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cdctgainma::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cdctgainma::Allzeros
    }
}
#[doc = "Field `CDCTGAINMA` writer - Internal. Only to be used through TI provided API."]
pub type CdctgainmaW<'a, REG> = crate::FieldWriter<'a, REG, 5, Cdctgainma>;
impl<'a, REG> CdctgainmaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cdctgainma::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cdctgainma::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn chfibw(&self) -> ChfibwR {
        ChfibwR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mge1srcsel(&self) -> Mge1srcselR {
        Mge1srcselR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdccolrst(&self) -> CdccolrstR {
        CdccolrstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdctgainex(&self) -> CdctgainexR {
        CdctgainexR::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdctgainma(&self) -> CdctgainmaR {
        CdctgainmaR::new(((self.bits >> 8) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn chfibw(&mut self) -> ChfibwW<Demmisc1Spec> {
        ChfibwW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mge1srcsel(&mut self) -> Mge1srcselW<Demmisc1Spec> {
        Mge1srcselW::new(self, 2)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cdccolrst(&mut self) -> CdccolrstW<Demmisc1Spec> {
        CdccolrstW::new(self, 4)
    }
    #[doc = "Bits 5:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cdctgainex(&mut self) -> CdctgainexW<Demmisc1Spec> {
        CdctgainexW::new(self, 5)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cdctgainma(&mut self) -> CdctgainmaW<Demmisc1Spec> {
        CdctgainmaW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmisc1Spec;
impl crate::RegisterSpec for Demmisc1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmisc1::R`](R) reader structure"]
impl crate::Readable for Demmisc1Spec {}
#[doc = "`write(|w| ..)` method takes [`demmisc1::W`](W) writer structure"]
impl crate::Writable for Demmisc1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMISC1 to value 0"]
impl crate::Resettable for Demmisc1Spec {
    const RESET_VALUE: u32 = 0;
}
