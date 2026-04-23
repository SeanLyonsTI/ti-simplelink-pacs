#[doc = "Register `CFG` reader"]
pub type R = crate::R<CfgSpec>;
#[doc = "Register `CFG` writer"]
pub type W = crate::W<CfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ch1en {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Enabled = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Ch1en> for bool {
    #[inline(always)]
    fn from(variant: Ch1en) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CH1EN` reader - Internal. Only to be used through TI provided API."]
pub type Ch1enR = crate::BitReader<Ch1en>;
impl Ch1enR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ch1en {
        match self.bits {
            true => Ch1en::Enabled,
            false => Ch1en::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Ch1en::Enabled
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Ch1en::Off
    }
}
#[doc = "Field `CH1EN` writer - Internal. Only to be used through TI provided API."]
pub type Ch1enW<'a, REG> = crate::BitWriter<'a, REG, Ch1en>;
impl<'a, REG> Ch1enW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Ch1en::Enabled)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Ch1en::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ch2en {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Topsm = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Norm = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Ch2en> for u8 {
    #[inline(always)]
    fn from(variant: Ch2en) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ch2en {
    type Ux = u8;
}
impl crate::IsEnum for Ch2en {}
#[doc = "Field `CH2EN` reader - Internal. Only to be used through TI provided API."]
pub type Ch2enR = crate::FieldReader<Ch2en>;
impl Ch2enR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ch2en> {
        match self.bits {
            2 => Some(Ch2en::Topsm),
            1 => Some(Ch2en::Norm),
            0 => Some(Ch2en::Off),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_topsm(&self) -> bool {
        *self == Ch2en::Topsm
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_norm(&self) -> bool {
        *self == Ch2en::Norm
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Ch2en::Off
    }
}
#[doc = "Field `CH2EN` writer - Internal. Only to be used through TI provided API."]
pub type Ch2enW<'a, REG> = crate::FieldWriter<'a, REG, 2, Ch2en>;
impl<'a, REG> Ch2enW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn topsm(self) -> &'a mut crate::W<REG> {
        self.variant(Ch2en::Topsm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn norm(self) -> &'a mut crate::W<REG> {
        self.variant(Ch2en::Norm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Ch2en::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ch3en {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Topsm = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Norm = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Ch3en> for u8 {
    #[inline(always)]
    fn from(variant: Ch3en) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ch3en {
    type Ux = u8;
}
impl crate::IsEnum for Ch3en {}
#[doc = "Field `CH3EN` reader - Internal. Only to be used through TI provided API."]
pub type Ch3enR = crate::FieldReader<Ch3en>;
impl Ch3enR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ch3en> {
        match self.bits {
            2 => Some(Ch3en::Topsm),
            1 => Some(Ch3en::Norm),
            0 => Some(Ch3en::Off),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_topsm(&self) -> bool {
        *self == Ch3en::Topsm
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_norm(&self) -> bool {
        *self == Ch3en::Norm
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Ch3en::Off
    }
}
#[doc = "Field `CH3EN` writer - Internal. Only to be used through TI provided API."]
pub type Ch3enW<'a, REG> = crate::FieldWriter<'a, REG, 2, Ch3en>;
impl<'a, REG> Ch3enW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn topsm(self) -> &'a mut crate::W<REG> {
        self.variant(Ch3en::Topsm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn norm(self) -> &'a mut crate::W<REG> {
        self.variant(Ch3en::Norm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Ch3en::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tsen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Tsen> for bool {
    #[inline(always)]
    fn from(variant: Tsen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TSEN` reader - Internal. Only to be used through TI provided API."]
pub type TsenR = crate::BitReader<Tsen>;
impl TsenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tsen {
        match self.bits {
            true => Tsen::One,
            false => Tsen::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Tsen::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Tsen::Zero
    }
}
#[doc = "Field `TSEN` writer - Internal. Only to be used through TI provided API."]
pub type TsenW<'a, REG> = crate::BitWriter<'a, REG, Tsen>;
impl<'a, REG> TsenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Tsen::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Tsen::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tsclr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Tsclr> for bool {
    #[inline(always)]
    fn from(variant: Tsclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TSCLR` writer - Internal. Only to be used through TI provided API."]
pub type TsclrW<'a, REG> = crate::BitWriter<'a, REG, Tsclr>;
impl<'a, REG> TsclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Tsclr::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Tsclr::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Prescal {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Div4 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div3 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div1 = 0,
}
impl From<Prescal> for u8 {
    #[inline(always)]
    fn from(variant: Prescal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Prescal {
    type Ux = u8;
}
impl crate::IsEnum for Prescal {}
#[doc = "Field `PRESCAL` reader - Internal. Only to be used through TI provided API."]
pub type PrescalR = crate::FieldReader<Prescal>;
impl PrescalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Prescal {
        match self.bits {
            3 => Prescal::Div4,
            2 => Prescal::Div3,
            1 => Prescal::Div2,
            0 => Prescal::Div1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div4(&self) -> bool {
        *self == Prescal::Div4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div3(&self) -> bool {
        *self == Prescal::Div3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Prescal::Div2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1(&self) -> bool {
        *self == Prescal::Div1
    }
}
#[doc = "Field `PRESCAL` writer - Internal. Only to be used through TI provided API."]
pub type PrescalW<'a, REG> = crate::FieldWriter<'a, REG, 2, Prescal, crate::Safe>;
impl<'a, REG> PrescalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div4(self) -> &'a mut crate::W<REG> {
        self.variant(Prescal::Div4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div3(self) -> &'a mut crate::W<REG> {
        self.variant(Prescal::Div3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Prescal::Div2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1(self) -> &'a mut crate::W<REG> {
        self.variant(Prescal::Div1)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ch1en(&self) -> Ch1enR {
        Ch1enR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ch2en(&self) -> Ch2enR {
        Ch2enR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ch3en(&self) -> Ch3enR {
        Ch3enR::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tsen(&self) -> TsenR {
        TsenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 7:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn prescal(&self) -> PrescalR {
        PrescalR::new(((self.bits >> 7) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ch1en(&mut self) -> Ch1enW<CfgSpec> {
        Ch1enW::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ch2en(&mut self) -> Ch2enW<CfgSpec> {
        Ch2enW::new(self, 1)
    }
    #[doc = "Bits 3:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ch3en(&mut self) -> Ch3enW<CfgSpec> {
        Ch3enW::new(self, 3)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tsen(&mut self) -> TsenW<CfgSpec> {
        TsenW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tsclr(&mut self) -> TsclrW<CfgSpec> {
        TsclrW::new(self, 6)
    }
    #[doc = "Bits 7:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn prescal(&mut self) -> PrescalW<CfgSpec> {
        PrescalW::new(self, 7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CfgSpec;
impl crate::RegisterSpec for CfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg::R`](R) reader structure"]
impl crate::Readable for CfgSpec {}
#[doc = "`write(|w| ..)` method takes [`cfg::W`](W) writer structure"]
impl crate::Writable for CfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CFG to value 0"]
impl crate::Resettable for CfgSpec {
    const RESET_VALUE: u32 = 0;
}
