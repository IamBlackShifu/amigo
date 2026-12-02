type BrandMarkProps = {
  className?: string;
  title?: string;
};

export function BrandMark({ className = "", title }: BrandMarkProps) {
  return <svg
    className={className}
    viewBox="0 0 64 64"
    role={title ? "img" : undefined}
    aria-hidden={title ? undefined : true}
    aria-label={title}
  >
    <defs>
      <linearGradient id="amigo-solar" x1="10" y1="54" x2="54" y2="10" gradientUnits="userSpaceOnUse">
        <stop stopColor="#ffbf3f" />
        <stop offset="1" stopColor="#6fffe0" />
      </linearGradient>
    </defs>
    <path className="brand-orbit" d="M8 32C8 18.7 18.7 8 32 8s24 10.7 24 24-10.7 24-24 24S8 45.3 8 32Z" />
    <path className="brand-glyph" d="m18 46 14-31 14 31M23 35h18" />
    <path className="brand-thread" d="M7 24c8 4 13 4 20 0 9-5 17-4 30 3" />
    <circle className="brand-node brand-node-one" cx="9" cy="23" r="2.6" />
    <circle className="brand-node brand-node-two" cx="55" cy="27" r="2.6" />
    <circle className="brand-core" cx="32" cy="35" r="2.4" />
  </svg>;
}
