document.addEventListener("DOMContentLoaded", () => {
  const menuTitle = document.querySelector(".menu-title");
  if (!menuTitle) return;

  const iconSvg = `
   <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" width="32" height="32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
   <polygon points="16,3 14,8 18,8" fill="currentColor" stroke="none" />
    <!-- Upper Tiered Lid -->
    <path d="M 9,14 C 10.5,10 21.5,10 23,14 Z" />
    <!-- Main Cylindrical Container -->
    <rect x="7" y="17.5" width="18" height="6.5" rx="2" />
    <!-- Pedestal Foot -->
    <path d="M 11,24 L 9.5,28 L 22.5,28 L 21,24" />
</svg>
  `;

  menuTitle.insertAdjacentHTML("afterbegin", iconSvg);
});
