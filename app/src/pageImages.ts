// Ảnh các trang của một Tài liệu: giữ lại trang đã xem và dựng sẵn trang lân
// cận, để lật trang không phải chờ dựng lại.
import { renderPage, type DocId } from "./engine";

export class PageImages {
  private pending = new Map<number, Promise<string>>();
  private ready = new Map<number, string>();
  /** Tăng mỗi lần `clear()`: ảnh dựng xong muộn của Tài liệu cũ bị bỏ. */
  private epoch = 0;

  constructor(
    private readonly doc: DocId,
    /** Độ phân giải các ảnh trong bộ nhớ này. */
    readonly dpi: number,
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
      const epoch = this.epoch;
      const request = renderPage(this.doc, page, this.dpi);
      p = request;
      this.pending.set(page, request);
      request.then(
        (url) => {
          // Đã xoá bộ nhớ (tab bị ẩn), hoặc trang đã bị bỏ khỏi bộ nhớ trong lúc dựng.
          if (epoch !== this.epoch || this.pending.get(page) !== request) URL.revokeObjectURL(url);
          else this.ready.set(page, url);
        },
        () => {
          if (this.pending.get(page) === request) this.pending.delete(page);
        },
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
    this.epoch += 1;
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
