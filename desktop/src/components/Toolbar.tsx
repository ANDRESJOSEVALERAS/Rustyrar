import React from "react";
import {
  CheckCircle2,
  ChevronRight,
  Eye,
  FolderArchive,
  FolderOpen,
  FolderOutput,
  HardDriveDownload,
  Lock,
  PackagePlus,
  Plus,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Badge, SimpleTooltip } from "@/components/ui/primitives";
import { basename } from "@/lib/format";
import type { ArchiveListing } from "@/types/archive";

interface ToolbarProps {
  listing: ArchiveListing | null;
  archiveSubPath: string;
  diskPath: string | null;
  selectedCount: number;
  previewOpen: boolean;
  onNavigateArchiveSubPath: (subPath: string) => void;
  onNavigateDiskPath: (path: string) => void;
  onOpenArchiveDialog: () => void;
  onOpenCreateDialog: () => void;
  onExtractHere: () => void;
  onExtractToFolder: () => void;
  onExtractCustom: () => void;
  onTestArchive: () => void;
  onTogglePreview: () => void;
  onEnterPassword: () => void;
  busy: boolean;
}

export function Toolbar({
  listing,
  archiveSubPath,
  diskPath,
  selectedCount,
  previewOpen,
  onNavigateArchiveSubPath,
  onNavigateDiskPath,
  onOpenArchiveDialog,
  onOpenCreateDialog,
  onExtractHere,
  onExtractToFolder,
  onExtractCustom,
  onTestArchive,
  onTogglePreview,
  onEnterPassword,
  busy,
}: ToolbarProps) {
  const archiveSegments = archiveSubPath ? archiveSubPath.split("/").filter(Boolean) : [];
  const diskSegments = diskPath
    ? diskPath.split(/[\\/]+/).filter(Boolean)
    : [];

  return (
    <div className="flex flex-col border-b border-[var(--rr-line)]">
      {/* Row 1: Breadcrumb Path Bar (Arke 44px pane row) */}
      <div className="flex h-11 items-center justify-between gap-2 px-3">
        <nav
          aria-label="Current location"
          className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto rounded-[var(--rr-r-8)] border border-[var(--rr-line)] bg-[var(--rr-wash)] px-2.5 py-1 text-[13px]"
        >
          {listing ? (
            <>
              <button
                type="button"
                onClick={() => onNavigateArchiveSubPath("")}
                className="inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-[var(--rr-r-4)] px-1.5 py-0.5 font-semibold text-foreground hover:bg-[var(--rr-wash-strong)]"
              >
                <FolderArchive className="size-3.5 text-[var(--rr-signal)]" />
                <span className="truncate max-w-[240px]">{basename(listing.archivePath)}</span>
              </button>
              {archiveSegments.map((seg, idx) => {
                const target = archiveSegments.slice(0, idx + 1).join("/");
                const isLast = idx === archiveSegments.length - 1;
                return (
                  <React.Fragment key={target}>
                    <ChevronRight className="size-3.5 shrink-0 text-[var(--rr-text-subtle)]" />
                    <button
                      type="button"
                      onClick={() => onNavigateArchiveSubPath(target)}
                      className={`shrink-0 cursor-pointer rounded-[var(--rr-r-4)] px-1.5 py-0.5 hover:bg-[var(--rr-wash-strong)] ${
                        isLast ? "font-semibold text-foreground" : "text-[var(--rr-text-muted)]"
                      }`}
                    >
                      {seg}
                    </button>
                  </React.Fragment>
                );
              })}
            </>
          ) : diskPath ? (
            <>
              {diskSegments.map((seg, idx) => {
                const rebuilt =
                  diskPath.includes("\\")
                    ? (idx === 0 && seg.endsWith(":") ? `${seg}\\` : diskSegments.slice(0, idx + 1).join("\\"))
                    : `/${diskSegments.slice(0, idx + 1).join("/")}`;
                const isLast = idx === diskSegments.length - 1;
                return (
                  <React.Fragment key={`${rebuilt}-${idx}`}>
                    {idx > 0 ? (
                      <ChevronRight className="size-3.5 shrink-0 text-[var(--rr-text-subtle)]" />
                    ) : null}
                    <button
                      type="button"
                      onClick={() => onNavigateDiskPath(rebuilt)}
                      className={`shrink-0 cursor-pointer rounded-[var(--rr-r-4)] px-1.5 py-0.5 hover:bg-[var(--rr-wash-strong)] ${
                        isLast ? "font-semibold text-foreground" : "text-[var(--rr-text-muted)]"
                      }`}
                    >
                      {seg}
                    </button>
                  </React.Fragment>
                );
              })}
            </>
          ) : (
            <span className="px-1 text-[var(--rr-text-subtle)]">No archive open</span>
          )}
        </nav>

        {listing ? (
          <div className="flex shrink-0 items-center gap-1.5">
            <Badge variant="default">{listing.formatLabel}</Badge>
            {listing.hasEncryptedEntries ? (
              <Button variant="ghost" size="sm" onClick={onEnterPassword}>
                <Lock data-icon="inline-start" />
                Password
              </Button>
            ) : null}
          </div>
        ) : null}
      </div>

      {/* Row 2: Contextual Action Bar */}
      <div className="flex h-11 items-center justify-between gap-2 border-t border-[var(--rr-line)] px-3">
        <div className="flex items-center gap-1.5 overflow-x-auto">
          <Button variant="outline" size="sm" onClick={onOpenArchiveDialog}>
            <FolderOpen data-icon="inline-start" />
            Open archive
          </Button>
          <Button
            variant={listing ? "secondary" : "default"}
            size="sm"
            onClick={onOpenCreateDialog}
          >
            <PackagePlus data-icon="inline-start" />
            {diskPath && selectedCount > 0 ? `Compress (${selectedCount})` : "Create archive"}
          </Button>

          {listing ? (
            <>
              <div className="mx-1 h-4 w-px bg-[var(--rr-line)]" />
              <Button variant="default" size="sm" disabled={busy} onClick={onExtractToFolder}>
                <FolderOutput data-icon="inline-start" />
                {selectedCount > 0 ? `Extract selected (${selectedCount})` : "Extract to folder"}
              </Button>
              <Button variant="secondary" size="sm" disabled={busy} onClick={onExtractHere}>
                <HardDriveDownload data-icon="inline-start" />
                Extract here
              </Button>
              <Button variant="ghost" size="sm" disabled={busy} onClick={onExtractCustom}>
                <Plus data-icon="inline-start" />
                Extract to…
              </Button>
              <Button variant="ghost" size="sm" disabled={busy} onClick={onTestArchive}>
                <CheckCircle2 data-icon="inline-start" />
                Test
              </Button>
            </>
          ) : null}
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          {listing ? (
            <SimpleTooltip content="Toggle Quick Look preview (Space)">
              <Button
                variant={previewOpen ? "secondary" : "ghost"}
                size="sm"
                onClick={onTogglePreview}
              >
                <Eye data-icon="inline-start" />
                Preview
              </Button>
            </SimpleTooltip>
          ) : null}
        </div>
      </div>
    </div>
  );
}
