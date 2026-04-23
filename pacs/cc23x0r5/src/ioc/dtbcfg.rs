#[doc = "Register `DTBCFG` reader"]
pub type R = crate::R<DtbcfgSpec>;
#[doc = "Register `DTBCFG` writer"]
pub type W = crate::W<DtbcfgSpec>;
#[doc = "Field `SVTSEL` reader - SVT DTB Mux selection"]
pub type SvtselR = crate::FieldReader;
#[doc = "Field `SVTSEL` writer - SVT DTB Mux selection"]
pub type SvtselW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `ULLSEL` reader - ULL DTB Mux selection"]
pub type UllselR = crate::FieldReader;
#[doc = "Field `ULLSEL` writer - ULL DTB Mux selection"]
pub type UllselW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Padsel {
    #[doc = "5: DTB\\[2:0\\]
selected"]
    Dtb2to0 = 5,
    #[doc = "4: DTB\\[5:3\\]
selected"]
    Dtb5to3 = 4,
    #[doc = "3: DTB\\[8:6\\]
selected"]
    Dtb8to6 = 3,
    #[doc = "2: DTB\\[11:9\\]
selected"]
    Dtb11to9 = 2,
    #[doc = "1: DTB\\[14:12\\]
selected"]
    Dtb14to12 = 1,
    #[doc = "0: DTB\\[15:13\\]
selected"]
    Dtb15to13 = 0,
}
impl From<Padsel> for u8 {
    #[inline(always)]
    fn from(variant: Padsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Padsel {
    type Ux = u8;
}
impl crate::IsEnum for Padsel {}
#[doc = "Field `PADSEL` reader - Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13."]
pub type PadselR = crate::FieldReader<Padsel>;
impl PadselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Padsel> {
        match self.bits {
            5 => Some(Padsel::Dtb2to0),
            4 => Some(Padsel::Dtb5to3),
            3 => Some(Padsel::Dtb8to6),
            2 => Some(Padsel::Dtb11to9),
            1 => Some(Padsel::Dtb14to12),
            0 => Some(Padsel::Dtb15to13),
            _ => None,
        }
    }
    #[doc = "DTB\\[2:0\\]
selected"]
    #[inline(always)]
    pub fn is_dtb2to0(&self) -> bool {
        *self == Padsel::Dtb2to0
    }
    #[doc = "DTB\\[5:3\\]
selected"]
    #[inline(always)]
    pub fn is_dtb5to3(&self) -> bool {
        *self == Padsel::Dtb5to3
    }
    #[doc = "DTB\\[8:6\\]
selected"]
    #[inline(always)]
    pub fn is_dtb8to6(&self) -> bool {
        *self == Padsel::Dtb8to6
    }
    #[doc = "DTB\\[11:9\\]
selected"]
    #[inline(always)]
    pub fn is_dtb11to9(&self) -> bool {
        *self == Padsel::Dtb11to9
    }
    #[doc = "DTB\\[14:12\\]
selected"]
    #[inline(always)]
    pub fn is_dtb14to12(&self) -> bool {
        *self == Padsel::Dtb14to12
    }
    #[doc = "DTB\\[15:13\\]
selected"]
    #[inline(always)]
    pub fn is_dtb15to13(&self) -> bool {
        *self == Padsel::Dtb15to13
    }
}
#[doc = "Field `PADSEL` writer - Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13."]
pub type PadselW<'a, REG> = crate::FieldWriter<'a, REG, 3, Padsel>;
impl<'a, REG> PadselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "DTB\\[2:0\\]
selected"]
    #[inline(always)]
    pub fn dtb2to0(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb2to0)
    }
    #[doc = "DTB\\[5:3\\]
selected"]
    #[inline(always)]
    pub fn dtb5to3(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb5to3)
    }
    #[doc = "DTB\\[8:6\\]
selected"]
    #[inline(always)]
    pub fn dtb8to6(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb8to6)
    }
    #[doc = "DTB\\[11:9\\]
selected"]
    #[inline(always)]
    pub fn dtb11to9(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb11to9)
    }
    #[doc = "DTB\\[14:12\\]
selected"]
    #[inline(always)]
    pub fn dtb14to12(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb14to12)
    }
    #[doc = "DTB\\[15:13\\]
selected"]
    #[inline(always)]
    pub fn dtb15to13(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb15to13)
    }
}
#[doc = "This bit is used to divide DTB\\[0\\]
output by 8.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dtb0div {
    #[doc = "1: Divide DTB\\[0\\]
output by 8"]
    En = 1,
    #[doc = "0: No divide"]
    Dis = 0,
}
impl From<Dtb0div> for bool {
    #[inline(always)]
    fn from(variant: Dtb0div) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DTB0DIV` reader - This bit is used to divide DTB\\[0\\]
output by 8."]
pub type Dtb0divR = crate::BitReader<Dtb0div>;
impl Dtb0divR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtb0div {
        match self.bits {
            true => Dtb0div::En,
            false => Dtb0div::Dis,
        }
    }
    #[doc = "Divide DTB\\[0\\]
output by 8"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dtb0div::En
    }
    #[doc = "No divide"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dtb0div::Dis
    }
}
#[doc = "Field `DTB0DIV` writer - This bit is used to divide DTB\\[0\\]
output by 8."]
pub type Dtb0divW<'a, REG> = crate::BitWriter<'a, REG, Dtb0div>;
impl<'a, REG> Dtb0divW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Divide DTB\\[0\\]
output by 8"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0div::En)
    }
    #[doc = "No divide"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0div::Dis)
    }
}
impl R {
    #[doc = "Bits 0:4 - SVT DTB Mux selection"]
    #[inline(always)]
    pub fn svtsel(&self) -> SvtselR {
        SvtselR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:12 - ULL DTB Mux selection"]
    #[inline(always)]
    pub fn ullsel(&self) -> UllselR {
        UllselR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:18 - Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13."]
    #[inline(always)]
    pub fn padsel(&self) -> PadselR {
        PadselR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 23 - This bit is used to divide DTB\\[0\\]
output by 8."]
    #[inline(always)]
    pub fn dtb0div(&self) -> Dtb0divR {
        Dtb0divR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - SVT DTB Mux selection"]
    #[inline(always)]
    #[must_use]
    pub fn svtsel(&mut self) -> SvtselW<DtbcfgSpec> {
        SvtselW::new(self, 0)
    }
    #[doc = "Bits 8:12 - ULL DTB Mux selection"]
    #[inline(always)]
    #[must_use]
    pub fn ullsel(&mut self) -> UllselW<DtbcfgSpec> {
        UllselW::new(self, 8)
    }
    #[doc = "Bits 16:18 - Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13."]
    #[inline(always)]
    #[must_use]
    pub fn padsel(&mut self) -> PadselW<DtbcfgSpec> {
        PadselW::new(self, 16)
    }
    #[doc = "Bit 23 - This bit is used to divide DTB\\[0\\]
output by 8."]
    #[inline(always)]
    #[must_use]
    pub fn dtb0div(&mut self) -> Dtb0divW<DtbcfgSpec> {
        Dtb0divW::new(self, 23)
    }
}
#[doc = "DTB configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtbcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtbcfgSpec;
impl crate::RegisterSpec for DtbcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtbcfg::R`](R) reader structure"]
impl crate::Readable for DtbcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`dtbcfg::W`](W) writer structure"]
impl crate::Writable for DtbcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTBCFG to value 0"]
impl crate::Resettable for DtbcfgSpec {
    const RESET_VALUE: u32 = 0;
}
