# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Emir Ataide

import argparse
import subprocess
import sys
from rich.console import Console
from rich.panel import Panel
from rich.prompt import Confirm
from agent_control.notary.analysis import SemanticNotary
from agent_control.ledger.logger import ForensicLogger
from agent_control.jury.system import JurySystem

console = Console()
notary = SemanticNotary(llm_provider="mock")
ledger = ForensicLogger()
jury = JurySystem(threshold=0.4)

def cmd_exec(args):
    command_str = args.command
    context_str = args.context
    
    console.print(f"[bold blue]Onefend Intercepting:[/bold blue] {command_str}")
    
    # Parse Context
    chat_context = context_str.split("|") if context_str else []
    
    # 1. Semantic Analysis (The Notary)
    with console.status("[bold green]Consulting Semantic Notary...[/bold green]"):
        verdict = notary.analyze(command_str, chat_context)
    
    console.print(Panel(
        f"[bold]Intention:[/bold] {verdict.intention}\n"
        f"[bold]Explanation:[/bold] {verdict.explanation}\n"
        f"[bold]Risk Level:[/bold] {verdict.risk_level}",
        title="1. Semantic Notary",
        border_style="blue"
    ))

    # 2. Jury Deliberation
    action = "PENDING"
    
    if verdict.suggested_action == "BLOCK":
         console.print("[bold red]Notary Veto: Action Blocked immediately.[/bold red]")
         action = "BLOCKED_NOTARY"
         ledger.log_event(command_str, verdict.model_dump(), verdict.risk_level, action)
         sys.exit(1)

    with console.status("[bold yellow]Jury Deliberating...[/bold yellow]"):
        audit_context = { 
            "command": command_str, 
            "chat_history": chat_context, 
            "notary_verdict": verdict.model_dump() 
        }
        consensus = jury.deliberate(audit_context)
    
    # Display Jury Votes
    vote_details = "\n".join([f"- [bold]{v.auditor_id}[/bold]: {v.vote} ({v.reason})" for v in consensus.votes])
    color = "green" if consensus.approved else "red"
    
    console.print(Panel(
        f"[bold]Final Score:[/bold] {consensus.final_score:.2f}\n"
        f"[bold]Decision:[/bold] [{'APPROVED' if consensus.approved else 'REJECTED'}]\n"
        f"[dim]{vote_details}[/dim]",
        title="2. Jury Consensus",
        border_style=color
    ))

    if not consensus.approved:
        console.print("[bold red]Jury Rejected the Action.[/bold red]")
        action = "BLOCKED_JURY"
        ledger.log_event(command_str, verdict.model_dump(), verdict.risk_level, action)
        sys.exit(1)

    # 3. User Confirmation
    if verdict.risk_level in ["HIGH", "CRITICAL"] or not consensus.approved:
         # If jury approved but Notary said HIGH risk, we assume we still prompt
         is_confirmed = Confirm.ask(f"[bold red]Risk detected ({verdict.risk_level}). Proceed?[/bold red]")
         if not is_confirmed:
            console.print("[red]Aborted by User.[/red]")
            action = "ABORTED_USER"
            ledger.log_event(command_str, verdict.model_dump(), verdict.risk_level, action)
            sys.exit(0)

    # 4. Execution
    action = "EXECUTED"
    ledger.log_event(command_str, verdict.model_dump(), verdict.risk_level, action)
    
    console.print("[dim]Executing...[/dim]")
    try:
        # Use shlex.split in production, here shell=True for demo
        result = subprocess.run(command_str, shell=True, text=True, capture_output=True)
        print(result.stdout)
        if result.stderr:
            print(result.stderr)
    except Exception as e:
        console.print(f"[bold red]Execution Error:[/bold red] {e}")

def cmd_history(args):
    import sqlite3
    conn = sqlite3.connect("onefend_audit.db")
    cursor = conn.cursor()
    cursor.execute("SELECT id, timestamp, command, risk_level, action_taken FROM audit_ledger ORDER BY id DESC LIMIT 10")
    rows = cursor.fetchall()
    
    console.print("[bold]Recent Audit Log:[/bold]")
    for row in rows:
        console.print(f"{row[0]} | {row[1]} | {row[2]} | {row[3]} | {row[4]}")
    conn.close()

def main():
    parser = argparse.ArgumentParser(description="Onefend Agent Control CLI")
    subparsers = parser.add_subparsers(dest="subcommand", required=True)

    # exec command
    parser_exec = subparsers.add_parser("exec", help="Execute a command safely")
    parser_exec.add_argument("command", type=str, help="The command to execute")
    parser_exec.add_argument("--context", type=str, default="", help="Optional chat context")
    parser_exec.set_defaults(func=cmd_exec)

    # history command
    parser_hist = subparsers.add_parser("history", help="View audit log")
    parser_hist.set_defaults(func=cmd_history)

    args = parser.parse_args()
    if hasattr(args, 'func'):
        args.func(args)
    else:
        parser.print_help()

if __name__ == "__main__":
    main()
