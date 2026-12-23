#[allow(dead_code)]
pub const KIRO_LOGO_SVG: &str = r##"<svg width="30" height="30" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="kiroDark" x1="6" y1="6" x2="58" y2="58" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#252832"/>
      <stop offset="100%" stop-color="#0E1016"/>
    </linearGradient>
    <radialGradient id="kiroCore" cx="40%" cy="35%" r="65%">
      <stop offset="0%" stop-color="#FFF6CE"/>
      <stop offset="50%" stop-color="#F2C656"/>
      <stop offset="100%" stop-color="#BD8724"/>
    </radialGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="15" fill="url(#kiroDark)" stroke="rgba(255,255,255,0.22)" stroke-width="1.4"/>
  <circle cx="32" cy="32" r="19" stroke="rgba(246,216,142,0.52)" stroke-width="2.4"/>
  <ellipse cx="32" cy="32" rx="19" ry="8" transform="rotate(-26 32 32)" stroke="rgba(250,224,158,0.62)" stroke-width="2.6"/>
  <circle cx="32" cy="32" r="7.5" fill="url(#kiroCore)"/>
  <ellipse cx="32" cy="32" rx="8.5" ry="19" transform="rotate(10 32 32)" stroke="rgba(255,236,178,0.72)" stroke-width="2.6"/>
</svg>"##;

pub const SEARCH_TIERS_OPTIONS: &str = r#"
<optgroup label="Very Private (Recommended)">
  <option value="https://www.startpage.com/sp/search?query=">Startpage (Default)</option>
  <option value="https://duckduckgo.com/?q=">DuckDuckGo</option>
  <option value="https://www.qwant.com/?q=">Qwant</option>
  <option value="https://search.brave.com/search?q=">Brave Search</option>
  <option value="https://www.mojeek.com/search?q=">Mojeek</option>
  <option value="https://kagi.com/search?q=">Kagi</option>
</optgroup>
<optgroup label="Mid Privacy">
  <option value="https://www.ecosia.org/search?q=">Ecosia</option>
  <option value="https://swisscows.com/en/web?query=">Swisscows</option>
  <option value="https://en.wikipedia.org/wiki/Special:Search?search=">Wikipedia</option>
</optgroup>
<optgroup label="Low Privacy">
  <option value="https://www.google.com/search?q=">Google</option>
</optgroup>
"#;
