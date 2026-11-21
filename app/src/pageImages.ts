// Ảnh các trang của Tài liệu đang mở: giữ lại trang đã xem và dựng sẵn trang
// lân cận, để lật trang không phải chờ dựng lại.
import { renderPage } from "./engine";

export class PageImages {
  private pending = new Map<number, Promise<string>>();
  private ready = new Map<number, string>();

  constructor(
    private readonly dpi: number,
    /** Số trang giữ tối đa; bỏ trang xa trang đang xem nhất khi vượt. */
    private readonly limit = 40,
  ) {}

  /** Ảnh đã dựng xong của trang (nếu có), để hiện ngay không chờ. */
  peek(page: number): string | undefined {
    return this.ready.get(page);
  }

  get(page: number): Promise<string> {
    let p = this.pending.get(page);
    if (!p) {
      p = renderPage(page, this.dpi);
      this.pending.set(page, p);
      p.then(
        (url) => this.ready.set(page, url),
        () => this.pending.delete(page),
      );
      this.evict(page);
    }
    return p;
  }

  /** Dựng sẵn (không chờ, bỏ qua lỗi). */
  prefetch(pages: number[]) {
    for (const p of pages) void this.get(p).catch(() => {});
  }

  clear() {
    for (const url of this.ready.values()) URL.revokeObjectURL(url);
    this.pending.clear();
    this.ready.clear();
  }

  private evict(current: number) {
    while (this.pending.size > this.limit) {
      const far = [...this.pending.keys()].reduce((a, b) => (Math.abs(b - current) > Math.abs(a - current) ? b : a));
      const url = this.ready.get(far);
      if (url) URL.revokeObjectURL(url);
      this.pending.delete(far);
      this.ready.delete(far);
    }
  }
}
