#[doc = "Register `IFADC0_ULNA` reader"]
pub type R = crate::R<Ifadc0UlnaSpec>;
#[doc = "Register `IFADC0_ULNA` writer"]
pub type W = crate::W<Ifadc0UlnaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Spare {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare> for u16 {
    #[inline(always)]
    fn from(variant: Spare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare {
    type Ux = u16;
}
impl crate::IsEnum for Spare {}
#[doc = "Field `SPARE` reader - Internal. Only to be used through TI provided API."]
pub type SpareR = crate::FieldReader<Spare>;
impl SpareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare> {
        match self.bits {
            65535 => Some(Spare::Allones),
            0 => Some(Spare::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare::Allzeros
    }
}
#[doc = "Field `SPARE` writer - Internal. Only to be used through TI provided API."]
pub type SpareW<'a, REG> = crate::FieldWriter<'a, REG, 16, Spare>;
impl<'a, REG> SpareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Aafcap {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Eng = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Ensd = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ens = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Aafcap> for u8 {
    #[inline(always)]
    fn from(variant: Aafcap) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Aafcap {
    type Ux = u8;
}
impl crate::IsEnum for Aafcap {}
#[doc = "Field `AAFCAP` reader - Internal. Only to be used through TI provided API."]
pub type AafcapR = crate::FieldReader<Aafcap>;
impl AafcapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Aafcap {
        match self.bits {
            3 => Aafcap::Eng,
            2 => Aafcap::Ensd,
            1 => Aafcap::Ens,
            0 => Aafcap::Dis,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_eng(&self) -> bool {
        *self == Aafcap::Eng
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ensd(&self) -> bool {
        *self == Aafcap::Ensd
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ens(&self) -> bool {
        *self == Aafcap::Ens
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Aafcap::Dis
    }
}
#[doc = "Field `AAFCAP` writer - Internal. Only to be used through TI provided API."]
pub type AafcapW<'a, REG> = crate::FieldWriter<'a, REG, 2, Aafcap, crate::Safe>;
impl<'a, REG> AafcapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn eng(self) -> &'a mut crate::W<REG> {
        self.variant(Aafcap::Eng)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ensd(self) -> &'a mut crate::W<REG> {
        self.variant(Aafcap::Ensd)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ens(self) -> &'a mut crate::W<REG> {
        self.variant(Aafcap::Ens)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Aafcap::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Int2adj {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Int2adj> for u8 {
    #[inline(always)]
    fn from(variant: Int2adj) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Int2adj {
    type Ux = u8;
}
impl crate::IsEnum for Int2adj {}
#[doc = "Field `INT2ADJ` reader - Internal. Only to be used through TI provided API."]
pub type Int2adjR = crate::FieldReader<Int2adj>;
impl Int2adjR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Int2adj> {
        match self.bits {
            15 => Some(Int2adj::Ones),
            0 => Some(Int2adj::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Int2adj::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Int2adj::Zeros
    }
}
#[doc = "Field `INT2ADJ` writer - Internal. Only to be used through TI provided API."]
pub type Int2adjW<'a, REG> = crate::FieldWriter<'a, REG, 4, Int2adj>;
impl<'a, REG> Int2adjW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Int2adj::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Int2adj::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcqen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Adcqen> for bool {
    #[inline(always)]
    fn from(variant: Adcqen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCQEN` reader - Internal. Only to be used through TI provided API."]
pub type AdcqenR = crate::BitReader<Adcqen>;
impl AdcqenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adcqen {
        match self.bits {
            true => Adcqen::En,
            false => Adcqen::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Adcqen::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Adcqen::Dis
    }
}
#[doc = "Field `ADCQEN` writer - Internal. Only to be used through TI provided API."]
pub type AdcqenW<'a, REG> = crate::BitWriter<'a, REG, Adcqen>;
impl<'a, REG> AdcqenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Adcqen::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Adcqen::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcien {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Adcien> for bool {
    #[inline(always)]
    fn from(variant: Adcien) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCIEN` reader - Internal. Only to be used through TI provided API."]
pub type AdcienR = crate::BitReader<Adcien>;
impl AdcienR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adcien {
        match self.bits {
            true => Adcien::En,
            false => Adcien::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Adcien::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Adcien::Dis
    }
}
#[doc = "Field `ADCIEN` writer - Internal. Only to be used through TI provided API."]
pub type AdcienW<'a, REG> = crate::BitWriter<'a, REG, Adcien>;
impl<'a, REG> AdcienW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Adcien::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Adcien::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ditheren {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Eng = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Ensd = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ens = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ditheren> for u8 {
    #[inline(always)]
    fn from(variant: Ditheren) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ditheren {
    type Ux = u8;
}
impl crate::IsEnum for Ditheren {}
#[doc = "Field `DITHEREN` reader - Internal. Only to be used through TI provided API."]
pub type DitherenR = crate::FieldReader<Ditheren>;
impl DitherenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ditheren {
        match self.bits {
            3 => Ditheren::Eng,
            2 => Ditheren::Ensd,
            1 => Ditheren::Ens,
            0 => Ditheren::Dis,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_eng(&self) -> bool {
        *self == Ditheren::Eng
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ensd(&self) -> bool {
        *self == Ditheren::Ensd
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ens(&self) -> bool {
        *self == Ditheren::Ens
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ditheren::Dis
    }
}
#[doc = "Field `DITHEREN` writer - Internal. Only to be used through TI provided API."]
pub type DitherenW<'a, REG> = crate::FieldWriter<'a, REG, 2, Ditheren, crate::Safe>;
impl<'a, REG> DitherenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn eng(self) -> &'a mut crate::W<REG> {
        self.variant(Ditheren::Eng)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ensd(self) -> &'a mut crate::W<REG> {
        self.variant(Ditheren::Ensd)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ens(self) -> &'a mut crate::W<REG> {
        self.variant(Ditheren::Ens)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ditheren::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dithertrim {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Ones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Dithertrim> for u8 {
    #[inline(always)]
    fn from(variant: Dithertrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dithertrim {
    type Ux = u8;
}
impl crate::IsEnum for Dithertrim {}
#[doc = "Field `DITHERTRIM` reader - Internal. Only to be used through TI provided API."]
pub type DithertrimR = crate::FieldReader<Dithertrim>;
impl DithertrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dithertrim> {
        match self.bits {
            7 => Some(Dithertrim::Ones),
            0 => Some(Dithertrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Dithertrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Dithertrim::Zeros
    }
}
#[doc = "Field `DITHERTRIM` writer - Internal. Only to be used through TI provided API."]
pub type DithertrimW<'a, REG> = crate::FieldWriter<'a, REG, 3, Dithertrim>;
impl<'a, REG> DithertrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Dithertrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dithertrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Extclk> for bool {
    #[inline(always)]
    fn from(variant: Extclk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EXTCLK` reader - Internal. Only to be used through TI provided API."]
pub type ExtclkR = crate::BitReader<Extclk>;
impl ExtclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Extclk {
        match self.bits {
            true => Extclk::En,
            false => Extclk::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Extclk::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Extclk::Dis
    }
}
#[doc = "Field `EXTCLK` writer - Internal. Only to be used through TI provided API."]
pub type ExtclkW<'a, REG> = crate::BitWriter<'a, REG, Extclk>;
impl<'a, REG> ExtclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Extclk::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Extclk::Dis)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare(&self) -> SpareR {
        SpareR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn aafcap(&self) -> AafcapR {
        AafcapR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn int2adj(&self) -> Int2adjR {
        Int2adjR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcqen(&self) -> AdcqenR {
        AdcqenR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcien(&self) -> AdcienR {
        AdcienR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ditheren(&self) -> DitherenR {
        DitherenR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dithertrim(&self) -> DithertrimR {
        DithertrimR::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn extclk(&self) -> ExtclkR {
        ExtclkR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare(&mut self) -> SpareW<Ifadc0UlnaSpec> {
        SpareW::new(self, 0)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn aafcap(&mut self) -> AafcapW<Ifadc0UlnaSpec> {
        AafcapW::new(self, 18)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn int2adj(&mut self) -> Int2adjW<Ifadc0UlnaSpec> {
        Int2adjW::new(self, 20)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcqen(&mut self) -> AdcqenW<Ifadc0UlnaSpec> {
        AdcqenW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcien(&mut self) -> AdcienW<Ifadc0UlnaSpec> {
        AdcienW::new(self, 25)
    }
    #[doc = "Bits 26:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ditheren(&mut self) -> DitherenW<Ifadc0UlnaSpec> {
        DitherenW::new(self, 26)
    }
    #[doc = "Bits 28:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dithertrim(&mut self) -> DithertrimW<Ifadc0UlnaSpec> {
        DithertrimW::new(self, 28)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn extclk(&mut self) -> ExtclkW<Ifadc0UlnaSpec> {
        ExtclkW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadc0_ulna::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadc0_ulna::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ifadc0UlnaSpec;
impl crate::RegisterSpec for Ifadc0UlnaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadc0_ulna::R`](R) reader structure"]
impl crate::Readable for Ifadc0UlnaSpec {}
#[doc = "`write(|w| ..)` method takes [`ifadc0_ulna::W`](W) writer structure"]
impl crate::Writable for Ifadc0UlnaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFADC0_ULNA to value 0"]
impl crate::Resettable for Ifadc0UlnaSpec {
    const RESET_VALUE: u32 = 0;
}
