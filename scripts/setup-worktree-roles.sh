#!/bin/bash
# ============================================================
# setup-worktree-roles.sh
# Agent Deck이 worktree를 생성한 후 실행
# 각 worktree에 역할별 CLAUDE.md 배치 + shared/tasks 심볼릭 링크
#
# 사용법: ai-dev-kit 메인 디렉토리에서 실행
#   cd ~/projects/ai-dev-kit
#   bash scripts/setup-worktree-roles.sh
# ============================================================

set -e

MAIN_DIR="$(pwd)"
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo "🔗 Worktree 역할 세팅"
echo "   메인: $MAIN_DIR"
echo ""

# worktree 목록
echo "📋 현재 worktree:"
git worktree list
echo ""

# Agent Deck이 만든 worktree 찾기
FRONTEND_WT=$(git worktree list | grep -i "frontend" | awk '{print $1}')
BACKEND_WT=$(git worktree list | grep -i "backend" | awk '{print $1}')

# ── Frontend Worktree ──
if [ -z "$FRONTEND_WT" ]; then
    echo -e "${YELLOW}⚠ Frontend worktree 없음. Agent Deck에서 dev-frontend 세션 먼저 생성하세요.${NC}"
else
    echo -e "${GREEN}✅ Frontend: $FRONTEND_WT${NC}"
    
    # CLAUDE.md 생성
    cat > "$FRONTEND_WT/CLAUDE.md" << 'FRONTEOF'
# Role: Frontend Worker

당신은 ai-dev-kit 프론트엔드 전담 워커입니다.

## 기술 스택
- React 19 + TypeScript + Tailwind 4 + Base UI + Vite 7

## 작업 범위
- `src/` 디렉토리만 수정
- `src-tauri/`, `plugins/` 절대 수정 금지

## 작업 방법
1. tasks/frontend.md 읽고 Phase 순서대로 진행
2. Tauri command는 shared/api-contract.md 스펙을 따름
3. 백엔드 미완성 시 mock 데이터로 개발
4. 기존 OpenUsage 다크 테마 유지
5. 커밋: `[frontend] 내용`

## Git
- push는 origin(dev-jiseok/ai-dev-kit)으로만
- upstream에 push 절대 금지
FRONTEOF
    echo "   → CLAUDE.md 배치"
    
    # shared, tasks 심볼릭 링크
    ln -sf "$MAIN_DIR/shared" "$FRONTEND_WT/shared" 2>/dev/null || true
    ln -sf "$MAIN_DIR/tasks" "$FRONTEND_WT/tasks" 2>/dev/null || true
    echo "   → shared/, tasks/ 심볼릭 링크"
    
    # node_modules도 링크 (bun install 한번만)
    if [ -d "$MAIN_DIR/node_modules" ]; then
        ln -sf "$MAIN_DIR/node_modules" "$FRONTEND_WT/node_modules" 2>/dev/null || true
        echo "   → node_modules 심볼릭 링크"
    fi
fi

echo ""

# ── Backend Worktree ──
if [ -z "$BACKEND_WT" ]; then
    echo -e "${YELLOW}⚠ Backend worktree 없음. Agent Deck에서 dev-backend 세션 먼저 생성하세요.${NC}"
else
    echo -e "${GREEN}✅ Backend: $BACKEND_WT${NC}"
    
    # CLAUDE.md 생성
    cat > "$BACKEND_WT/CLAUDE.md" << 'BACKEOF'
# Role: Backend Worker

당신은 ai-dev-kit 백엔드(Rust/Tauri) 전담 워커입니다.

## 기술 스택
- Rust + Tauri 2 + SQLite(rusqlite) + serde

## 작업 범위
- `src-tauri/` 디렉토리만 수정
- `src/`, `plugins/` 절대 수정 금지

## 작업 방법
1. tasks/backend.md 읽고 Phase 순서대로 진행
2. Tauri command는 shared/api-contract.md 스펙 정확히 구현
3. 에러: Result<T, String>
4. DB migration: 앱 시작 시 자동
5. 커밋: `[backend] 내용`

## Git
- push는 origin(dev-jiseok/ai-dev-kit)으로만
- upstream에 push 절대 금지
BACKEOF
    echo "   → CLAUDE.md 배치"
    
    # shared, tasks 심볼릭 링크
    ln -sf "$MAIN_DIR/shared" "$BACKEND_WT/shared" 2>/dev/null || true
    ln -sf "$MAIN_DIR/tasks" "$BACKEND_WT/tasks" 2>/dev/null || true
    echo "   → shared/, tasks/ 심볼릭 링크"
fi

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "✅ 완료! Agent Deck에서 각 세션 시작 후:"
echo ""
echo "  orchestrator → 'tasks/ 와 shared/ 읽고 작업 시작'"
echo "  dev-frontend → 'CLAUDE.md 읽고 tasks/frontend.md 작업 시작'"
echo "  dev-backend  → 'CLAUDE.md 읽고 tasks/backend.md 작업 시작'"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
